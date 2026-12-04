<?php

declare(strict_types=1);

use Tests\Support\Constants;

// T032: port of crates/wattlark-server/tests/us1_register_and_record.rs (T027): registering a
// plug records it; recording survives restarts.

test('us1_as1_register_starts_recording_within_10s', function () {
    $this->withOwner();
    $start = $this->now();
    $f = $this->registerPlug();
    $this->settle();
    $this->runSecs(10);

    $first = DB::selectOne('SELECT min(ts_ms) AS m FROM readings WHERE device_id = ?', [$f->device])->m;
    expect($first)->not->toBeNull('readings stored');
    expect($first - $start)->toBeLessThanOrEqual(10_000, 'first reading after '.($first - $start).' ms');
    $tagged = $this->scalar(
        'SELECT count(*) FROM readings WHERE device_id = ? AND shop_id = ? AND machine_id = ?',
        [$f->device, $f->shop, $f->machine],
    );
    expect($tagged)->toBe($this->countRows('readings'), 'every reading tagged with shop, machine, plug');
    expect($tagged)->toBeGreaterThanOrEqual(10);
});

test('us1_as2_95_percent_of_2s_windows_filled', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->settle();
    $t0 = $this->now();
    $this->runSecs(600);

    $windows = $this->scalar(
        "SELECT count(DISTINCT (ts_ms - $t0) / 2000) FROM readings
         WHERE device_id = {$f->device} AND ts_ms >= $t0 AND ts_ms < $t0 + 600000
           AND voltage_v IS NOT NULL AND current_a IS NOT NULL",
    );
    expect($windows * 100)->toBeGreaterThanOrEqual(300 * 95, "$windows of 300 windows filled");
});

test('us1_as3_recording_resumes_after_restart', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->settle();
    $this->runSecs(3);
    $this->restart();
    $restarted = $this->now();
    $this->settle();
    $this->runSecs(3);

    $after = $this->scalar('SELECT count(*) FROM readings WHERE device_id = ? AND ts_ms > ?', [$f->device, $restarted]);
    expect($after)->toBeGreaterThanOrEqual(3, "only $after readings after restart");
});

test('us1_as4_duplicate_mac_rejected', function () {
    $this->withOwner();
    $f = $this->registerPlug();

    $r = $this->register($f->shop, $f->account, Constants::PLUG_MAC, null);
    expect($r->status())->toBe(409);
    expect($r->json('error'))->toBe('mac_taken');
    // Same MAC in another format and another shop.
    $shop2 = $this->createShop('Second');
    $acc2 = $this->createAccount($shop2, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    $r = $this->register($shop2, $acc2, str_replace(':', '-', strtolower(Constants::PLUG_MAC)), null);
    expect($r->status())->toBe(409, $r->getContent());
    expect($r->json('error'))->toBe('mac_taken');
    expect($this->countRows('devices'))->toBe(1);
});

test('plug_replaced_readings_follow_assignment_history', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->settle();
    $this->runSecs(3);

    $newMac = 'AA:BB:CC:DD:EE:02';
    $this->addPlug('192.168.1.51', $newMac);
    expect($this->scan($f->shop, $f->account)->status())->toBe(200);
    $r = $this->register($f->shop, $f->account, $newMac, null);
    expect($r->status())->toBe(201, $r->getContent());
    $new = $r->json('id');
    $this->settle();
    // Swap between ticks (a reading taken at the swap instant keeps the assignment it was
    // stored under; readings are never rewritten).
    $this->advance(500);
    $swap = $this->now();
    $r = $this->apiPut("/api/machines/{$f->machine}/device", ['device_id' => $new]);
    expect($r->status())->toBe(200, $r->getContent());
    expect($r->json('device_id'))->toBe($new);
    $this->runSecs(3);

    [$old, $m] = [$f->device, $f->machine];
    $q = fn (string $sql): int => $this->scalar($sql);
    // Assignment rows are half-open [from_ms, to_ms): the swap instant belongs to the new plug.
    // Old plug: on the machine before the swap, unassigned after.
    expect($q("SELECT count(*) FROM readings WHERE device_id=$old AND ts_ms<$swap AND machine_id IS NOT $m"))->toBe(0);
    expect($q("SELECT count(*) FROM readings WHERE device_id=$old AND ts_ms<$swap"))->toBeGreaterThanOrEqual(3);
    expect($q("SELECT count(*) FROM readings WHERE device_id=$old AND ts_ms>=$swap AND machine_id IS NOT NULL"))->toBe(0);
    // New plug: unassigned before, on the machine after.
    expect($q("SELECT count(*) FROM readings WHERE device_id=$new AND ts_ms<$swap AND machine_id IS NOT NULL"))->toBe(0);
    expect($q("SELECT count(*) FROM readings WHERE device_id=$new AND ts_ms>=$swap AND machine_id=$m"))->toBeGreaterThanOrEqual(3);
    // Both plugs attributed to the machine over time.
    expect($q("SELECT count(DISTINCT device_id) FROM readings WHERE machine_id=$m"))->toBe(2);
    expect($q("SELECT count(*) FROM machine_devices WHERE machine_id=$m"))->toBe(2);
});
