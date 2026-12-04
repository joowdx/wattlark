<?php

declare(strict_types=1);

use App\Drivers\Fake\PlugState;

// T043: the live stream contract (contracts/compat.md §9, research R6) against the running
// recorder: the opening snapshot sorted by device id, a `state` then a `reading` event per device,
// alphabetical keys, a `:` comment every 15 s and the end of the stream after 10 minutes. Each
// poll of the feed is one resume of the stream (Tests\Support\SseStream).

const LIVE_STATE_KEYS = ['device_id', 'gap_cause', 'machine_id', 'since_ms', 'state'];
const LIVE_READING_KEYS = ['current_a', 'device_id', 'machine_id', 'power_w', 'relay_on', 'ts_ms', 'voltage_v'];

/**
 * Three plugs on the shop, registered in this order: the fixture's, one on no machine, one that
 * never answers (no reading yet).
 *
 * @return array{0: object, 1: int, 2: int}
 */
function liveThreePlugs(): array
{
    $t = test();
    $f = $t->registerPlug();
    $t->addPlug('192.168.1.51', 'AA:BB:CC:DD:EE:02');
    $t->scan($f->shop, $f->account);
    $loose = $t->register($f->shop, $f->account, 'AA:BB:CC:DD:EE:02', null)->json('id');
    // Registered without a scan and not on the LAN: polled, but no reading ever.
    $silent = $t->register($f->shop, $f->account, 'AA:BB:CC:DD:EE:03', null)->json('id');

    return [$f, $loose, $silent];
}

/** The JSON key order of every `data:` line in a raw event-stream body. */
function liveDataKeyOrders(string $raw): array
{
    preg_match_all('/^data: (.*)$/m', $raw, $m);

    return array_map(fn (string $d): array => array_keys(json_decode($d, true, flags: JSON_THROW_ON_ERROR)), $m[1]);
}

test('opening_snapshot_is_sorted_by_device_id_state_then_reading', function () {
    $this->withOwner();
    [$f, $loose, $silent] = liveThreePlugs();
    // Another shop's plug never shows up in this shop's stream.
    $other = $this->createShop('Other');
    $oa = $this->createAccount($other, 'other@example.com', 'x-pass-1');
    $this->addPlug('192.168.2.10', 'AA:BB:CC:00:00:09');
    $this->scan($other, $oa);
    $this->register($other, $oa, 'AA:BB:CC:00:00:09', null);
    $this->runSecs(2);
    expect([$f->device, $loose, $silent])->toBe([$f->device, $f->device + 1, $f->device + 2]);

    $s = $this->stream("/api/shops/{$f->shop}/live");
    expect($s->status())->toBe(200)
        ->and($s->contentType())->toStartWith('text/event-stream');
    $opening = [];
    while (($e = $s->nextWithin(1)) !== null) {
        $opening[] = [$e['event'], $e['data']['device_id']];
        expect($this->keysOf($e['data']))->toBe($e['event'] === 'state' ? LIVE_STATE_KEYS : LIVE_READING_KEYS);
    }
    expect($opening)->toBe([
        ['state', $f->device], ['reading', $f->device],
        ['state', $loose], ['reading', $loose],
        ['state', $silent],
    ]);
});

test('events_have_alphabetical_keys_and_no_id_or_retry_fields', function () {
    $this->withOwner();
    [$f] = liveThreePlugs();
    $this->runSecs(2);

    $s = $this->stream("/api/shops/{$f->shop}/live");
    $s->drain(1);
    $this->step();
    $f->plug->set(fn (PlugState $p) => $p->relayOn = false);
    $this->step();
    $s->drain(1);
    $raw = $s->buf;

    expect($raw)->not->toMatch('/^(id|retry):/m');
    $orders = liveDataKeyOrders($raw);
    expect(count($orders))->toBeGreaterThanOrEqual(8, $raw);
    foreach ($orders as $keys) {
        $sorted = $keys;
        sort($sorted, SORT_STRING);
        expect($keys)->toBe($sorted, $raw);
    }
    // Floats keep their fraction, as serde_json writes them.
    $d = $f->device;
    $m = $f->machine;
    expect($raw)->toMatch("/^data: \\{\"current_a\":0\\.01,\"device_id\":$d,\"machine_id\":$m,\"power_w\":2\\.0,\"relay_on\":true,\"ts_ms\":\\d+,\"voltage_v\":230\\.0\\}$/m")
        ->and($raw)->toContain("data: {\"device_id\":$d,\"gap_cause\":null,\"machine_id\":$m,\"since_ms\":")
        ->and($raw)->toContain('"state":"relay_off"}');
});

test('a_reading_about_once_a_second_and_a_state_only_on_change', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);

    $s = $this->stream("/api/shops/{$f->shop}/live");
    expect($s->next()['event'])->toBe('state')
        ->and($s->next()['event'])->toBe('reading');
    $ts = [];
    for ($i = 0; $i < 5; $i++) {
        $this->step();
        $e = $s->next();
        expect($e['event'])->toBe('reading');
        $ts[] = $e['data']['ts_ms'];
        expect($s->nextWithin(3))->toBeNull('one event per new reading, no repeated state');
    }
    for ($i = 1; $i < 5; $i++) {
        expect($ts[$i] - $ts[$i - 1])->toBe(1000);
    }
});

test('disabling_a_device_sends_disabled', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);
    $s = $this->stream("/api/shops/{$f->shop}/live");
    $s->next();
    $s->next();

    $at = $this->now();
    expect($this->apiPost("/api/devices/{$f->device}/disable")->status())->toBe(200);
    $this->step();
    do {
        $e = $s->next();
    } while ($e['event'] !== 'state');
    expect($e['data'])->toBe([
        'device_id' => $f->device, 'gap_cause' => null, 'machine_id' => $f->machine,
        'since_ms' => $at, 'state' => 'disabled',
    ]);
});

test('keep_alive_comment_every_15_s_and_the_stream_ends_after_10_minutes', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);

    // Every poll interval passes on the fake clock; the recorder does not run meanwhile, so
    // nothing changes after the opening snapshot.
    $clock = $this->clock();
    $opened = $clock->monoMs();
    $comments = [];
    $looked = $opened; // when the feed last read the snapshot (before its sleep advanced the clock)
    $s = $this->stream("/api/shops/{$f->shop}/live", function (int $ms) use ($clock, &$looked): void {
        $looked = $clock->monoMs();
        $clock->advance($ms);
    });
    $s->drain(1);
    $opening = $s->buf;
    expect($opening)->toStartWith('event: state')
        ->and(substr_count($opening, "\n\n"))->toBe(2);
    $seen = 0;
    while (! $s->ended()) {
        $s->drain(1);
        $n = substr_count($s->buf, ": \n\n");
        if ($n > $seen) {
            $comments[] = ($s->ended() ? $clock->monoMs() : $looked) - $opened;
            $seen = $n;
        }
        expect($clock->monoMs() - $opened)->toBeLessThanOrEqual(600_000, 'still open after 10 minutes');
    }

    expect($clock->monoMs() - $opened)->toBe(600_000, 'ends after 10 minutes')
        ->and($comments)->toBe(range(15_000, 600_000, 15_000))
        ->and(substr($s->buf, strlen($opening)))->toBe(str_repeat(": \n\n", 40));
});
