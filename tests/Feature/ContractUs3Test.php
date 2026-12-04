<?php

declare(strict_types=1);

use App\Drivers\Fake\PlugState;
use App\Http\LiveFeed;
use App\Recorder\LiveSnapshot;
use Illuminate\Testing\TestResponse;

// T029: port of crates/wattlark-server/tests/contract_us3.rs (T052): status, the live feed,
// events, readings and device enable/disable. The last two tests are PHP-only:
// they drive the status route and the live feed from a hand-written live snapshot (R6).

const EVENT_KEYS = ['actor_user_id', 'cause', 'detail', 'device_id', 'ended_ms', 'id', 'kind', 'machine_id', 'shop_id', 'started_ms'];
const US3_DEVICE_KEYS = ['account_id', 'driver', 'enabled', 'id', 'last_ip', 'mac', 'machine_id', 'model', 'shop_id'];
const STATUS_KEYS = ['device_id', 'gap_cause', 'ip', 'kind', 'last_reading', 'machine_id', 'machine_name', 'since_ms', 'state'];
const READING_KEYS = ['current_a', 'power_w', 'relay_on', 'ts_ms', 'voltage_v'];
const MINUTE_KEYS = ['current_avg_a', 'energy_wh', 'minute_ms', 'power_avg_w', 'power_max_w', 'power_min_w', 'relay_off_any', 'samples', 'voltage_avg_v'];

/** @return list<int> */
function eventIds(TestResponse $r): array
{
    return array_map(fn (array $e): int => $e['id'], $r->json());
}

test('status_route', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $idle = $this->createMachine($f->shop, 'Dryer 9');
    $this->runSecs(2);

    $r = $this->apiGet("/api/shops/{$f->shop}/status");
    expect($r->status())->toBe(200, $r->getContent())
        ->and($this->keysOf($r->json()))->toBe(['generated_ms', 'machines', 'shop_id', 'unassigned'])
        ->and($r->json('unassigned'))->toBe([])
        ->and($r->json('generated_ms'))->toBe($this->now());
    $machines = collect($r->json('machines'));
    expect($machines)->toHaveCount(2);
    foreach ($machines as $m) {
        expect($this->keysOf($m))->toBe(STATUS_KEYS);
    }
    $m = $machines->firstWhere('machine_id', $f->machine);
    expect($m['machine_name'])->toBe('Washer 1')
        ->and($m['kind'])->toBe('washer')
        ->and($this->keysOf($m['last_reading']))->toBe(READING_KEYS);

    $u = $machines->firstWhere('machine_id', $idle);
    expect($u['state'])->toBe('unassigned')
        ->and($u['device_id'])->toBeNull()
        ->and($u['ip'])->toBeNull()
        ->and($u['last_reading'])->toBeNull()
        ->and($u['since_ms'])->toBeInt();

    expect($this->apiGet('/api/shops/999/status')->status())->toBe(404)
        ->and($this->anonymous('GET', "/api/shops/{$f->shop}/status")->status())->toBe(401);
});

test('live_route_sends_state_then_readings', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);

    $s = $this->stream("/api/shops/{$f->shop}/live");
    expect($s->status())->toBe(200)
        ->and($s->contentType())->toStartWith('text/event-stream');

    $first = $s->next();
    expect($first['event'])->toBe('state')
        ->and($this->keysOf($first['data']))->toBe(['device_id', 'gap_cause', 'machine_id', 'since_ms', 'state'])
        ->and($first['data']['device_id'])->toBe($f->device)
        ->and($first['data']['state'])->toBe('recording');
    $second = $s->next();
    $want = [...READING_KEYS, 'device_id', 'machine_id'];
    sort($want);
    expect($second['event'])->toBe('reading')
        ->and($this->keysOf($second['data']))->toBe($want);
    $ts = $second['data']['ts_ms'];

    $this->step();
    do {
        $next = $s->next();
    } while ($next['event'] !== 'reading');
    expect($next['data']['machine_id'])->toBe($f->machine)
        ->and($next['data']['ts_ms'])->toBeGreaterThan($ts);

    // A state change is pushed too.
    $f->plug->set(fn (PlugState $p) => $p->relayOn = false);
    $this->step();
    do {
        $state = $s->next();
    } while ($state['event'] !== 'state');
    expect($state['data']['state'])->toBe('relay_off');

    expect($this->stream('/api/shops/999/live')->status())->toBe(404)
        ->and($this->anonymous('GET', "/api/shops/{$f->shop}/live")->status())->toBe(401);
});

test('events_route_filters_and_pages', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $base = $this->now() - 600_000;
    $made = [];
    for ($i = 0; $i < 5; $i++) {
        $made[] = (int) DB::selectOne(
            "INSERT INTO events (shop_id, device_id, machine_id, kind, cause, started_ms, ended_ms)
             VALUES (?, ?, ?, 'gap', 'plug_error', ?, ?) RETURNING id",
            [$f->shop, $f->device, $f->machine, $base + $i * 1000, $base + $i * 1000 + 500],
        )->id;
    }
    $made = array_reverse($made);

    $q = "/api/events?shop_id={$f->shop}&cause=plug_error";
    $r = $this->apiGet("$q&limit=2");
    expect($r->status())->toBe(200, $r->getContent());
    $page = eventIds($r);
    expect($page)->toBe(array_slice($made, 0, 2))
        ->and($this->keysOf($r->json(0)))->toBe(EVENT_KEYS);
    $r = $this->apiGet("$q&limit=2&before_id={$page[1]}");
    expect(eventIds($r))->toBe(array_slice($made, 2, 2));
    expect($this->apiGet("$q&before_id={$made[4]}")->getContent())->toBe('[]');

    foreach ([
        '',
        "shop_id={$f->shop}&limit=501",
        "shop_id={$f->shop}&limit=0",
        "shop_id={$f->shop}&kind=nonsense",
        "shop_id={$f->shop}&cause=nonsense",
        "shop_id={$f->shop}&from_ms=x",
    ] as $bad) {
        $r = $this->apiGet("/api/events?$bad");
        expect($r->status())->toBe(400, "$bad: {$r->getContent()}")
            ->and($r->json('error'))->toBe('invalid');
    }
    expect($this->apiGet('/api/events?shop_id=999')->status())->toBe(404)
        ->and($this->apiGet("/api/events?shop_id={$f->shop}&limit=500")->status())->toBe(200)
        ->and($this->anonymous('GET', "/api/events?shop_id={$f->shop}")->status())->toBe(401);
});

test('readings_route', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $now = $this->now();

    $q = fn (int $from, int $to): string => "/api/readings?device_id={$f->device}&from_ms=$from&to_ms=$to";
    $r = $this->apiGet($q($now - 10_000, $now + 1));
    expect($r->status())->toBe(200, $r->getContent());
    $rows = $r->json();
    expect(count($rows))->toBeGreaterThanOrEqual(3, $r->getContent());
    foreach ($rows as $row) {
        expect($this->keysOf($row))->toBe(READING_KEYS);
    }
    $ts = array_column($rows, 'ts_ms');
    for ($i = 1; $i < count($ts); $i++) {
        expect($ts[$i - 1])->toBeLessThan($ts[$i], 'oldest first: '.json_encode($ts));
    }

    // Older than a year: minute summaries.
    $minute = intdiv($now - 400 * 86_400_000, 60_000) * 60_000;
    $this->recStore()->writer()->insert(
        'INSERT INTO readings_minute (device_id, minute_ms, shop_id, machine_id, samples,
             power_avg_w, power_min_w, power_max_w, voltage_avg_v, current_avg_a, energy_wh,
             relay_off_any)
         VALUES (?, ?, ?, ?, 60, 100.0, 90.0, 110.0, 230.0, 0.5, 1.6, 0)',
        [$f->device, $minute, $f->shop, $f->machine],
    );
    $r = $this->apiGet($q($minute - 60_000, $minute + 60_000));
    expect($r->status())->toBe(200, $r->getContent())
        ->and($r->json())->toHaveCount(1)
        ->and($this->keysOf($r->json(0)))->toBe(MINUTE_KEYS)
        ->and($r->json('0.minute_ms'))->toBe($minute);

    foreach ([
        $q($now, $now),
        $q($now, $now - 1),
        $q($now - 86_400_001, $now),
        '/api/readings?from_ms='.($now - 1000)."&to_ms=$now",
    ] as $path) {
        $r = $this->apiGet($path);
        expect($r->status())->toBe(400, "$path: {$r->getContent()}");
    }
    expect($this->apiGet($q($now - 86_400_000, $now))->status())->toBe(200)
        ->and($this->apiGet('/api/readings?device_id=999&from_ms='.($now - 1000)."&to_ms=$now")->status())->toBe(404)
        ->and($this->anonymous('GET', $q($now - 1000, $now))->status())->toBe(401);
});

test('enable_disable_routes', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);
    $disable = "/api/devices/{$f->device}/disable";
    $enable = "/api/devices/{$f->device}/enable";

    $audits = fn (): int => $this->countRows('audit_log');
    $events = fn (): int => $this->countRows('events');
    [$a0, $e0] = [$audits(), $events()];
    $r = $this->apiPost($disable);
    expect($r->status())->toBe(200, $r->getContent())
        ->and($this->keysOf($r->json()))->toBe(US3_DEVICE_KEYS)
        ->and($r->json('enabled'))->toBeFalse()
        ->and($audits())->toBe($a0 + 1)
        ->and($events())->toBe($e0 + 1);

    // Repeating it changes nothing and records nothing.
    $r = $this->apiPost($disable);
    expect($r->status())->toBe(200, $r->getContent())
        ->and($r->json('enabled'))->toBeFalse()
        ->and($audits())->toBe($a0 + 1)
        ->and($events())->toBe($e0 + 1);

    $r = $this->apiPost($enable);
    expect($r->status())->toBe(200, $r->getContent())
        ->and($this->keysOf($r->json()))->toBe(US3_DEVICE_KEYS)
        ->and($r->json('enabled'))->toBeTrue()
        ->and($audits())->toBe($a0 + 2)
        ->and($events())->toBe($e0 + 2)
        ->and($this->apiGet("/api/shops/{$f->shop}/devices")->json('0.enabled'))->toBeTrue();

    foreach (['/api/devices/999/enable', '/api/devices/999/disable'] as $path) {
        expect($this->apiPost($path)->status())->toBe(404, $path);
    }
    expect($audits())->toBe($a0 + 2)
        ->and($this->anonymous('POST', $disable)->status())->toBe(401)
        ->and($this->apiGet($disable)->status())->toBe(405);
});

/** A snapshot entry as the recorder writes it (LiveSnapshot docblock). */
function snapshotDevice(object $f, string $state, int $readingNo, ?array $reading, ?string $gapCause = null, int $sinceMs = 1000): array
{
    return [
        'device_id' => $f->device, 'machine_id' => $f->machine, 'shop_id' => $f->shop,
        'state' => $state, 'gap_cause' => $gapCause, 'since_ms' => $sinceMs,
        'ip' => '192.168.1.50', 'reading_no' => $readingNo, 'reading' => $reading,
    ];
}

function snapshotReading(int $ts, float $power = 2.0): array
{
    return ['ts_ms' => $ts, 'power_w' => $power, 'voltage_v' => 230.0, 'current_a' => 0.01, 'relay_on' => true];
}

/** The body of an event stream, captured through eventStream's ob_flush calls. */
function streamBody(TestResponse $r): string
{
    $out = '';
    ob_start(function (string $buf) use (&$out): string {
        $out .= $buf;

        return '';
    });
    try {
        $r->baseResponse->sendContent();
    } finally {
        ob_end_clean();
    }

    return $out;
}

test('status_route_reads_the_live_snapshot', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $idle = $this->createMachine($f->shop, 'Dryer 9');
    $loose = $this->register($f->shop, $f->account, 'AA:BB:CC:DD:EE:07', null)->json('id');
    $now = $this->now();
    app(LiveSnapshot::class)->write($f->shop, $now, [snapshotDevice($f, 'recording', 3, snapshotReading($now - 500))]);

    $r = $this->apiGet("/api/shops/{$f->shop}/status");
    expect($r->status())->toBe(200, $r->getContent())
        ->and($this->keysOf($r->json()))->toBe(['generated_ms', 'machines', 'shop_id', 'unassigned'])
        ->and($r->json('generated_ms'))->toBe($now);
    $machines = collect($r->json('machines'));
    foreach ($machines as $m) {
        expect($this->keysOf($m))->toBe(STATUS_KEYS);
    }
    $m = $machines->firstWhere('machine_id', $f->machine);
    expect($m['state'])->toBe('recording')
        ->and($m['ip'])->toBe('192.168.1.50')
        ->and($m['machine_name'])->toBe('Washer 1')
        ->and($this->keysOf($m['last_reading']))->toBe(READING_KEYS);
    // Sorted keys and floats with a fraction, as serde_json writes them.
    expect($r->getContent())->toContain('"last_reading":{"current_a":0.01,"power_w":2.0,"relay_on":true,"ts_ms":'.($now - 500).',"voltage_v":230.0}');
    $u = $machines->firstWhere('machine_id', $idle);
    expect($u['state'])->toBe('unassigned')
        ->and($u['device_id'])->toBeNull()
        ->and($u['since_ms'])->toBeInt();
    // A plug the recorder has not reported yet: recording since now, no reading, last known IP.
    expect($r->json('unassigned'))->toHaveCount(1)
        ->and($r->json('unassigned.0.device_id'))->toBe($loose)
        ->and($r->json('unassigned.0.state'))->toBe('recording')
        ->and($r->json('unassigned.0.since_ms'))->toBe($now)
        ->and($r->json('unassigned.0.last_reading'))->toBeNull();

    // Disabled in the database wins over a stale snapshot.
    $this->apiPost("/api/devices/{$f->device}/disable");
    $m = collect($this->apiGet("/api/shops/{$f->shop}/status")->json('machines'))->firstWhere('machine_id', $f->machine);
    expect($m['state'])->toBe('disabled')
        ->and($m['since_ms'])->toBe($now);
});

test('live_route_reads_the_live_snapshot', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $snap = app(LiveSnapshot::class);
    $t0 = $this->now();
    $snap->write($f->shop, $t0, [snapshotDevice($f, 'recording', 1, snapshotReading($t0))]);

    // Each poll the test plays the recorder: a new reading, then a state change, then the same
    // reading again (no event), then nothing for 15 s (one keep-alive).
    $script = [
        1 => fn () => $snap->write($f->shop, $t0 + 1000, [snapshotDevice($f, 'recording', 2, snapshotReading($t0 + 1000, 5.5))]),
        2 => fn () => $snap->write($f->shop, $t0 + 2000, [snapshotDevice($f, 'relay_off', 2, snapshotReading($t0 + 1000, 5.5), sinceMs: 2000)]),
        3 => fn () => $snap->write($f->shop, $t0 + 3000, [snapshotDevice($f, 'relay_off', 2, snapshotReading($t0 + 1000, 5.5), sinceMs: 2000)]),
    ];
    $polls = 0;
    $clock = $this->clock();
    $this->app->instance(LiveFeed::class, new LiveFeed(
        $snap,
        $clock,
        sleep: function (int $ms) use (&$polls, $script, $clock): void {
            $clock->advance($ms);
            $polls++;
            ($script[$polls] ?? fn () => null)();
        },
        maxMs: 16_000,
    ));

    $r = $this->apiGet("/api/shops/{$f->shop}/live");
    expect($r->getStatusCode())->toBe(200)
        ->and($r->headers->get('content-type'))->toStartWith('text/event-stream');
    $d = $f->device;
    $m = $f->machine;
    expect(streamBody($r))->toBe(
        "event: state\ndata: {\"device_id\":$d,\"gap_cause\":null,\"machine_id\":$m,\"since_ms\":1000,\"state\":\"recording\"}\n\n"
        ."event: reading\ndata: {\"current_a\":0.01,\"device_id\":$d,\"machine_id\":$m,\"power_w\":2.0,\"relay_on\":true,\"ts_ms\":$t0,\"voltage_v\":230.0}\n\n"
        ."event: reading\ndata: {\"current_a\":0.01,\"device_id\":$d,\"machine_id\":$m,\"power_w\":5.5,\"relay_on\":true,\"ts_ms\":".($t0 + 1000).",\"voltage_v\":230.0}\n\n"
        ."event: state\ndata: {\"device_id\":$d,\"gap_cause\":null,\"machine_id\":$m,\"since_ms\":2000,\"state\":\"relay_off\"}\n\n"
        .": \n\n"
    );
    expect($polls)->toBe(64);

    expect($this->apiGet('/api/shops/999/live')->status())->toBe(404)
        ->and($this->anonymous('GET', "/api/shops/{$f->shop}/live")->status())->toBe(401);
});
