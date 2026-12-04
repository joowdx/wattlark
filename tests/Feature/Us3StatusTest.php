<?php

declare(strict_types=1);

use App\Drivers\DriverError;
use App\Drivers\Fake\PlugState;
use App\Store\EventRow;
use Tests\Support\Constants;

// T036: port of crates/wattlark-server/tests/us3_status.rs (T051): US3 — the owner sees live
// readings, device status and the event log (US3-AS1 … AS4).

const US3_PLUG2_IP = '192.168.1.51';
const US3_PLUG2_MAC = 'AA:BB:CC:00:00:02';

function us3Status(int $shop): array
{
    $r = test()->apiGet("/api/shops/$shop/status");
    expect($r->status())->toBe(200, $r->getContent());

    return $r->json();
}

function us3Machine(array $status, int $id): array
{
    foreach ($status['machines'] as $m) {
        if ($m['machine_id'] === $id) {
            return $m;
        }
    }
    throw new RuntimeException("machine $id in ".json_encode($status));
}

/** @param  array{0: int, 1: int, 2: int}  $at  shop, device, machine */
function us3InsertEvent(array $at, string $kind, ?string $cause, int $started, ?int $ended): int
{
    [$shop, $device, $machine] = $at;

    return (int) test()->recStore()->writer()->selectOne(
        'INSERT INTO events (shop_id, device_id, machine_id, kind, cause, started_ms, ended_ms)
         VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id',
        [$shop, $device, $machine, $kind, $cause, $started, $ended],
    )->id;
}

/** @return list<int> */
function us3Ids(array $v): array
{
    return array_map(fn (array $e): int => $e['id'], $v);
}

test('us3_as1_status_reading_at_most_2s_old', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);

    $s = us3Status($f->shop);
    expect($s['shop_id'])->toBe($f->shop);
    $m = us3Machine($s, $f->machine);
    expect($m['state'])->toBe('recording', json_encode($m));
    expect($m['device_id'])->toBe($f->device);
    expect($m['ip'])->toBe(Constants::PLUG_IP);
    $ts = $m['last_reading']['ts_ms'];
    expect($this->now() - $ts)->toBeLessThanOrEqual(2000, 'reading '.($this->now() - $ts).' ms old');

    // The next poll shows up in the next status request.
    $f->plug->set(fn (PlugState $p) => $p->powerW = 1500.0);
    $this->step();
    $m = us3Machine(us3Status($f->shop), $f->machine);
    expect($m['last_reading']['power_w'])->toBe(1500.0);
    $ts2 = $m['last_reading']['ts_ms'];
    expect($ts2 > $ts && $this->now() - $ts2 <= 2000)->toBeTrue();
});

test('us3_as2_status_shows_gap_cause', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $m2 = $this->createMachine($f->shop, 'Washer 2');
    $plug2 = $this->addPlug(US3_PLUG2_IP, US3_PLUG2_MAC);
    $this->scan($f->shop, $f->account);
    $r = $this->register($f->shop, $f->account, US3_PLUG2_MAC, $m2);
    expect($r->status())->toBe(201, $r->getContent());
    $d2 = $r->json('id');
    $this->runSecs(3);
    $last = $this->lastReadingMs($d2);

    $plug2->set(fn (PlugState $p) => $p->failure = DriverError::unreachable('no answer'));
    $this->runSecs(12);

    $s = us3Status($f->shop);
    $m = us3Machine($s, $m2);
    expect($m['state'])->toBe('gap', json_encode($m));
    expect($m['gap_cause'])->toBe('plug_unreachable');
    expect($m['since_ms'])->toBe($last);
    expect($m['last_reading']['ts_ms'])->toBe($last);
    $gap = $this->eventsFor($d2)[0];
    expect($gap->startedMs)->toBe($last);

    // The other plug is unaffected.
    $m1 = us3Machine($s, $f->machine);
    expect($m1['state'])->toBe('recording');
    expect($m1['gap_cause'])->toBeNull();
});

test('us3_as3_events_filtered_newest_first', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $base = $this->now() - 3_600_000;
    $at = [$f->shop, $f->device, $f->machine];
    $e1 = us3InsertEvent($at, 'gap', 'plug_unreachable', $base, $base + 60_000);
    $e2 = us3InsertEvent($at, 'relay_off', null, $base + 120_000, $base + 180_000);
    $e3 = us3InsertEvent($at, 'gap', 'router_unreachable', $base + 600_000, null);

    // Another machine in the same shop, and another shop.
    $m2 = $this->createMachine($f->shop, 'Washer 2');
    $this->addPlug(US3_PLUG2_IP, US3_PLUG2_MAC);
    $this->scan($f->shop, $f->account);
    $d2 = $this->register($f->shop, $f->account, US3_PLUG2_MAC, $m2)->json('id');
    $e4 = us3InsertEvent([$f->shop, $d2, $m2], 'gap', 'plug_unreachable', $base + 30_000, $base + 90_000);
    $other = $this->createShop('Other');
    $oa = $this->createAccount($other, 'other@example.com', 'x-pass-1');
    $om = $this->createMachine($other, 'Dryer 1');
    $this->addPlug('192.168.2.10', 'AA:BB:CC:00:00:03');
    $this->scan($other, $oa);
    $od = $this->register($other, $oa, 'AA:BB:CC:00:00:03', $om)->json('id');
    $e5 = us3InsertEvent([$other, $od, $om], 'gap', 'plug_unreachable', $base + 10_000, $base + 20_000);

    $get = function (string $q): array {
        $r = $this->apiGet("/api/events?$q");
        expect($r->status())->toBe(200, "$q: ".$r->getContent());

        return $r->json();
    };

    $all = $get("shop_id={$f->shop}");
    $allIds = us3Ids($all);
    expect($allIds)->not->toContain($e5, "other shop's event listed");
    $mine = array_values(array_filter($allIds, fn (int $i): bool => in_array($i, [$e1, $e2, $e3, $e4], true)));
    expect($mine)->toBe([$e3, $e2, $e4, $e1], 'newest first');
    $starts = array_map(fn (array $e): int => $e['started_ms'], $all);
    for ($i = 1; $i < count($starts); $i++) {
        expect($starts[$i - 1])->toBeGreaterThanOrEqual($starts[$i], json_encode($starts));
    }

    $byMachine = $get("shop_id={$f->shop}&machine_id={$f->machine}&to_ms=".($base + 700_000));
    expect(us3Ids($byMachine))->toBe([$e3, $e2, $e1]);

    // Time range: events overlapping [base + 50 s, base + 150 s).
    $ranged = $get("shop_id={$f->shop}&machine_id={$f->machine}&from_ms=".($base + 50_000).'&to_ms='.($base + 150_000));
    expect(us3Ids($ranged))->toBe([$e2, $e1]);

    $byCause = $get("shop_id={$f->shop}&kind=gap&cause=plug_unreachable&to_ms=".($base + 700_000));
    expect(us3Ids($byCause))->toBe([$e4, $e1]);

    $byDevice = $get("shop_id={$f->shop}&device_id=$d2");
    expect(array_intersect(us3Ids($byDevice), [$e1, $e2, $e3]))->toBe([]);
    expect(us3Ids($byDevice))->toContain($e4);
});

test('us3_as4_disable_recorded_with_owner', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $owner = $this->ownerId();

    $at = $this->now();
    $r = $this->apiPost("/api/devices/{$f->device}/disable", []);
    expect($r->status())->toBe(200, $r->getContent());
    expect($r->json('enabled'))->toBeFalse();

    $m = us3Machine(us3Status($f->shop), $f->machine);
    expect($m['state'])->toBe('disabled', json_encode($m));
    expect($m['since_ms'])->toBe($at);

    $ev = $this->shopEvents($f->shop, 'device_disabled');
    expect($ev)->toHaveCount(1, print_r($ev, true));
    expect($ev[0]->actorUserId)->toBe($owner);
    expect($ev[0]->startedMs)->toBe($at);
    expect($ev[0]->endedMs)->toBe($at);
    expect($ev[0]->deviceId)->toBe($f->device);
    expect($ev[0]->machineId)->toBe($f->machine);
    $audits = $this->scalar(
        "SELECT count(*) FROM audit_log WHERE entity = 'device' AND entity_id = {$f->device}
         AND action = 'disable' AND actor_user_id = $owner",
    );
    expect($audits)->toBe(1);

    // Not polled while disabled.
    $last = $this->lastReadingMs($f->device);
    $this->runSecs(5);
    expect($this->lastReadingMs($f->device))->toBe($last);
    expect(array_filter($this->eventsFor($f->device), fn (EventRow $e) => $e->kind === 'gap'))->toBe([]);

    $r = $this->apiPost("/api/devices/{$f->device}/enable", []);
    expect($r->status())->toBe(200, $r->getContent());
    expect($r->json('enabled'))->toBeTrue();
    $this->runSecs(3);
    expect($this->lastReadingMs($f->device))->toBeGreaterThan($last);
    $ev = $this->shopEvents($f->shop, 'device_enabled');
    expect($ev)->toHaveCount(1);
    expect($ev[0]->actorUserId)->toBe($owner);
    $m = us3Machine(us3Status($f->shop), $f->machine);
    expect($m['state'])->toBe('recording', json_encode($m));
});

test('disable_closes_open_gap_and_relay_off', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);
    $f->plug->set(fn (PlugState $p) => $p->relayOn = false);
    $this->runSecs(2);
    $f->plug->set(fn (PlugState $p) => $p->failure = DriverError::unreachable('no answer'));
    $this->runSecs(12);
    $open = function (array $ev): array {
        $k = array_map(fn (EventRow $e) => $e->kind, array_filter($ev, fn (EventRow $e) => $e->endedMs === null));
        sort($k);

        return $k;
    };
    expect($open($this->eventsFor($f->device)))->toBe(['gap', 'relay_off']);

    $at = $this->now();
    $r = $this->apiPost("/api/devices/{$f->device}/disable", []);
    expect($r->status())->toBe(200, $r->getContent());
    $ev = $this->eventsFor($f->device);
    expect($open($ev))->toBe([], print_r($ev, true));
    foreach ($ev as $e) {
        if ($e->kind === 'gap' || $e->kind === 'relay_off') {
            expect($e->endedMs)->toBe($at, print_r($e, true));
        }
    }
    $this->runSecs(3);
    expect($open($this->eventsFor($f->device)))->toBe([]);
});

test('status_lists_plugs_on_no_machine_as_unassigned', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->addPlug(US3_PLUG2_IP, US3_PLUG2_MAC);
    $this->scan($f->shop, $f->account);
    $r = $this->register($f->shop, $f->account, US3_PLUG2_MAC, null);
    expect($r->status())->toBe(201, $r->getContent());
    $loose = $r->json('id');
    $this->runSecs(3);

    $s = us3Status($f->shop);
    expect($s['machines'])->toHaveCount(1);
    $u = $s['unassigned'];
    expect($u)->toHaveCount(1, json_encode($s));
    expect($u[0]['device_id'])->toBe($loose);
    expect($u[0]['mac'])->toBe(US3_PLUG2_MAC);
    expect($u[0]['ip'])->toBe(US3_PLUG2_IP);
    expect($u[0]['state'])->toBe('recording');
    expect($u[0]['last_reading']['power_w'])->toBe(2.0);
    expect($u[0])->not->toHaveKey('password');
});
