<?php

declare(strict_types=1);

use App\Drivers\DriverError;
use App\Drivers\Fake\PlugState;
use App\Recorder\NetDiag\Diagnosis;
use App\Store\EventRow;
use Tests\Support\Constants;

// T035: port of crates/wattlark-server/tests/us2_witness.rs (T042): US2 — every loss of
// metering is recorded with its cause (US2-AS1 … US2-AS8).

/**
 * @param  list<EventRow>  $ev
 * @return list<EventRow>
 */
function wGaps(array $ev): array
{
    return wOfKind($ev, 'gap');
}

/**
 * @param  list<EventRow>  $ev
 * @return list<EventRow>
 */
function wOfKind(array $ev, string $kind): array
{
    return array_values(array_filter($ev, fn (EventRow $e): bool => $e->kind === $kind));
}

function wUnreachable(PlugState $s): void
{
    $s->failure = DriverError::unreachable('no answer');
}

/** First reading of `$device` at or after `$ms`. */
function wFirstReadingFrom(int $device, int $ms): int
{
    return test()->scalar("SELECT min(ts_ms) FROM readings WHERE device_id = $device AND ts_ms >= $ms");
}

test('us2_as1_unplug_records_plug_restarted_gap', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(5);
    $last = $this->lastReadingMs($f->device);

    // Unplugged for 60 s: no answer at all, then it boots with a fresh on-time.
    $f->plug->set(wUnreachable(...));
    $this->runSecs(60);
    $unpluggedUntil = $this->now();
    $f->plug->set(function (PlugState $s): void {
        $s->failure = null;
        $s->onTimeS = 3;
    });
    $this->runSecs(3);

    $ev = $this->eventsFor($f->device);
    $g = wGaps($ev);
    expect($g)->toHaveCount(1, 'one gap: '.print_r($ev, true));
    $g = $g[0];
    expect($g->cause)->toBe('plug_restarted', print_r($g, true));
    expect($g->startedMs)->toBe($last);
    $back = wFirstReadingFrom($f->device, $unpluggedUntil);
    expect($g->endedMs)->toBe($back);
    expect($back - $g->startedMs)->toBeGreaterThanOrEqual(60_000);
    expect($g->machineId)->toBe($f->machine);
    expect(wOfKind($ev, 'plug_restarted'))->toBe([], 'the restart refines the gap, no second event');
});

test('us2_as2_plug_off_wifi_records_plug_unreachable_until_readings_resume', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $last = $this->lastReadingMs($f->device);

    $f->plug->set(wUnreachable(...));
    $this->runSecs(15);
    $ev = $this->eventsFor($f->device);
    $g = wGaps($ev);
    expect($g)->toHaveCount(1, print_r($ev, true));
    expect($g[0]->cause)->toBe('plug_unreachable');
    expect($g[0]->startedMs)->toBe($last);
    expect($g[0]->endedMs)->toBeNull('open while the plug is away');
    expect($this->diag()->calls())->toBe([Constants::PLUG_IP], 'diagnosed once');

    $this->runSecs(30);
    $ev = $this->eventsFor($f->device);
    expect(wGaps($ev))->toHaveCount(1, 'still one gap');
    expect(wGaps($ev)[0]->endedMs)->toBeNull();

    $backFrom = $this->now();
    $f->plug->set(fn (PlugState $s) => $s->failure = null);
    $this->runSecs(2);
    $ev = $this->eventsFor($f->device);
    $g = wGaps($ev);
    expect($g)->toHaveCount(1);
    expect($g[0]->cause)->toBe('plug_unreachable');
    expect($g[0]->endedMs)->toBe(wFirstReadingFrom($f->device, $backFrom));
});

test('us2_as3_server_network_loss_is_server_offline', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);

    $this->lan()->setReachable(false);
    $this->diag()->setDefault(Diagnosis::serverOffline("server has no route to the plug's network"));
    $this->runSecs(15);
    $this->lan()->setReachable(true);
    $this->runSecs(2);

    $ev = $this->eventsFor($f->device);
    $g = wGaps($ev);
    expect($g)->toHaveCount(1, print_r($ev, true));
    expect($g[0]->cause)->toBe('server_offline');
    expect($g[0]->endedMs)->not->toBeNull();
    expect($g[0]->detail)->toContain('no route');
});

test('us2_as4_server_stopped_for_5_minutes_records_server_stopped_for_every_plug', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $mac2 = 'AA:BB:CC:DD:EE:02';
    $this->addPlug('192.168.1.51', $mac2);
    expect($this->scan($f->shop, $f->account)->status())->toBe(200);
    $r = $this->register($f->shop, $f->account, $mac2, null);
    expect($r->status())->toBe(201, $r->getContent());
    $d2 = $r->json('id');
    $this->runSecs(5);
    $last = [$this->lastReadingMs($f->device), $this->lastReadingMs($d2)];

    $this->restartAfter(5 * 60_000);
    $restartedAt = $this->now();
    $this->runSecs(3);

    foreach ([$f->device, $d2] as $i => $dev) {
        $ev = $this->eventsFor($dev);
        $g = wGaps($ev);
        expect($g)->toHaveCount(1, "device $dev: ".print_r($ev, true));
        expect($g[0]->cause)->toBe('server_stopped');
        expect($g[0]->startedMs)->toBe($last[$i]);
        $ended = $g[0]->endedMs;
        expect($ended)->not->toBeNull('closed');
        expect($ended)->toBeGreaterThanOrEqual($restartedAt, 'covers the whole stop');
        expect($ended - $last[$i])->toBeGreaterThanOrEqual(5 * 60_000);
        $next = wFirstReadingFrom($dev, $last[$i] + 1);
        expect($ended)->toBeLessThanOrEqual($next, 'does not cover readings');
    }
});

test('us2_as5_changed_password_records_auth_failed_and_retries_once_a_minute', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $last = $this->lastReadingMs($f->device);
    $statusChanges = "SELECT count(*) FROM audit_log WHERE entity = 'account' AND action = 'status_change'
         AND entity_id = {$f->account} AND actor_user_id IS NULL";

    // Changed in the TP-Link app: the stored password no longer works.
    $f->plug->set(fn (PlugState $s) => $s->password = 'changed-in-the-app-9');
    $callsBefore = $f->plug->calls();
    $attemptsAt = [];
    for ($s = 0; $s < 130; $s++) {
        $c = $f->plug->calls();
        $this->step();
        if ($f->plug->calls() > $c) {
            $attemptsAt[] = $s;
        }
    }
    for ($i = 1; $i < count($attemptsAt); $i++) {
        expect($attemptsAt[$i] - $attemptsAt[$i - 1])
            ->toBeGreaterThanOrEqual(60, 'retries at most once a minute: '.json_encode($attemptsAt));
    }
    expect($f->plug->calls() - $callsBefore)
        ->toBeGreaterThanOrEqual(2, 'it keeps retrying: '.json_encode($attemptsAt))
        ->toBeLessThanOrEqual(3, 'it keeps retrying: '.json_encode($attemptsAt));

    $ev = $this->eventsFor($f->device);
    $g = wGaps($ev);
    expect($g)->toHaveCount(1, print_r($ev, true));
    expect($g[0]->cause)->toBe('auth_failed');
    expect($g[0]->startedMs)->toBe($last);
    expect($g[0]->endedMs)->toBeNull();

    $accounts = $this->apiGet("/api/shops/{$f->shop}/accounts");
    expect($accounts->json('0.status'))->toBe('needs_password', $accounts->getContent());
    expect($this->scalar($statusChanges))->toBe(1, 'one entry going down');

    // The owner enters the new password: the next poll works and the account is ok again.
    $r = $this->apiPut("/api/accounts/{$f->account}/password", ['password' => 'changed-in-the-app-9']);
    expect($r->status())->toBe(200, $r->getContent());
    $this->runSecs(2);
    $ev = $this->eventsFor($f->device);
    $g = wGaps($ev);
    expect($g)->toHaveCount(1);
    expect($g[0]->cause)->toBe('auth_failed');
    expect($g[0]->endedMs)->not->toBeNull('closed when readings resume');
    $accounts = $this->apiGet("/api/shops/{$f->shop}/accounts");
    expect($accounts->json('0.status'))->toBe('ok');
    expect($this->scalar($statusChanges))->toBe(2, 'one entry each way');
    $data = array_map(
        fn (object $r): string => $r->data,
        $this->recStore()->reader()->select("SELECT data FROM audit_log WHERE action = 'status_change' ORDER BY seq"),
    );
    expect(str_contains($data[0], 'needs_password') && str_contains($data[1], '"ok"'))->toBeTrue(json_encode($data));
});

test('us2_as6_relay_switched_off_records_relay_off_until_back_on', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);

    $f->plug->set(function (PlugState $s): void {
        $s->relayOn = false;
        $s->onTimeS = 0;
    });
    $this->step();
    $offAt = $this->now();
    $this->runSecs(20);
    $ev = $this->eventsFor($f->device);
    $off = wOfKind($ev, 'relay_off');
    expect($off)->toHaveCount(1, print_r($ev, true));
    expect($off[0]->startedMs)->toBe($offAt);
    expect($off[0]->endedMs)->toBeNull();

    $f->plug->set(function (PlugState $s): void {
        $s->relayOn = true;
        $s->onTimeS = 0;
    });
    $this->step();
    $onAt = $this->now();
    $this->runSecs(3);
    $ev = $this->eventsFor($f->device);
    $off = wOfKind($ev, 'relay_off');
    expect($off)->toHaveCount(1);
    expect($off[0]->endedMs)->toBe($onAt);
    expect($off[0]->machineId)->toBe($f->machine);
    expect(wGaps($ev))->toBe([], 'readings never stopped: '.print_r($ev, true));
    expect(wOfKind($ev, 'plug_restarted'))->toBe([], 'a seen switch-off is not a restart');
});

test('us2_as7_restart_within_the_threshold_records_plug_restarted', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);

    // Power blip between two polls: correct reading, but the on-time restarted.
    $f->plug->set(fn (PlugState $s) => $s->onTimeS = 1);
    $this->step();
    $at = $this->now();
    $this->runSecs(3);

    // Short outage, well under the 10 s threshold, then back with a fresh on-time.
    $f->plug->set(wUnreachable(...));
    $this->runSecs(4);
    $f->plug->set(function (PlugState $s): void {
        $s->failure = null;
        $s->onTimeS = 2;
    });
    $this->runSecs(2);

    $ev = $this->eventsFor($f->device);
    expect(wGaps($ev))->toBe([], print_r($ev, true));
    $r = wOfKind($ev, 'plug_restarted');
    expect($r)->toHaveCount(2, print_r($ev, true));
    expect($r[0]->startedMs)->toBe($at);
    expect($r[0]->endedMs)->toBe($at, 'instant event');
    expect($r[0]->cause)->toBeNull();
    expect($r[1]->detail)->toContain('cannot be ruled out');
});

test('us2_as8_events_cannot_be_edited_or_deleted', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $f->plug->set(wUnreachable(...));
    $this->runSecs(12);
    $f->plug->set(fn (PlugState $s) => $s->failure = null);
    $this->runSecs(2);
    $ev = $this->eventsFor($f->device);
    $g = wGaps($ev)[0];
    expect($g->endedMs)->not->toBeNull();

    // Through the API: there is no way to change or remove an event.
    foreach (['DELETE', 'PATCH', 'PUT'] as $m) {
        $r = $this->api($m, "/api/events/{$g->id}", []);
        expect($r->status())->toBeIn([404, 405], "$m → {$r->status()}");
    }

    // Straight at the database: refused too.
    $w = $this->recStore()->writer();
    foreach ([
        "DELETE FROM events WHERE id = {$g->id}",
        "UPDATE events SET cause = 'plug_error' WHERE id = {$g->id}",
        "UPDATE events SET ended_ms = ended_ms + 1 WHERE id = {$g->id}",
        "UPDATE events SET started_ms = started_ms + 1 WHERE id = {$g->id}",
        "UPDATE events SET detail = 'nothing happened' WHERE id = {$g->id}",
    ] as $sql) {
        $failed = false;
        try {
            $w->statement($sql);
        } catch (Throwable) {
            $failed = true;
        }
        expect($failed)->toBeTrue($sql);
    }
    expect($this->eventsFor($f->device))->toEqual($ev, 'unchanged');
});
