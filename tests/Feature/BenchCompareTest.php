<?php

// T062: `wattlark:bench-compare` (contracts/cli.md, 006 US1-AS2). One plug, one hour recorded by
// the Rust server, then the new server's first hour; the new hour must cover at least as many
// seconds, and every second it misses must fall inside a recorded gap.

use Illuminate\Database\ConnectionInterface;
use Illuminate\Support\Facades\Artisan;
use Symfony\Component\Console\Output\BufferedOutput;

const BC_HOUR_S = 3600;
// The Rust run's last reading is at RUST_END_MS - 1000; the new server starts at NEW_START_MS.
const BC_RUST_END_MS = 1_780_000_000_000;
const BC_NEW_START_MS = BC_RUST_END_MS + 600_000;

/**
 * A device with a Rust hour and a new-server hour of readings, one a second, except the seconds
 * (offsets into each hour) listed in `$rustMissing` and `$newMissing`.
 *
 * @param  list<int>  $rustMissing
 * @param  list<int>  $newMissing
 * @param  list<array{0: int, 1: ?int}>  $gaps  gap events [started_ms, ended_ms] on the device
 */
function bcBench(object $t, array $rustMissing, array $newMissing, array $gaps = []): int
{
    $shop = $t->storeShop();
    $account = $t->storeAccount($shop);
    $machine = $t->storeMachine($shop);
    $device = $t->storeDevice($shop, $account, 'AA:BB:CC:DD:EE:01', $machine);
    // Another device's readings never count.
    $other = $t->storeDevice($shop, $account, 'AA:BB:CC:DD:EE:02', $t->storeMachine($shop, 'Dryer 1', 'dryer'));

    $t->recStore()->transaction(function (ConnectionInterface $tx) use ($shop, $machine, $device, $other, $rustMissing, $newMissing, $gaps): void {
        $tx->insert('INSERT INTO server_runs (started_ms, heartbeat_ms, version) VALUES (?, ?, ?)',
            [BC_RUST_END_MS - 2 * BC_HOUR_S * 1000, BC_RUST_END_MS, '0.1.0']);
        $tx->insert('INSERT INTO server_runs (started_ms, heartbeat_ms, version) VALUES (?, ?, ?)',
            [BC_NEW_START_MS, BC_NEW_START_MS + BC_HOUR_S * 1000, (string) config('wattlark.version')]);
        $insert = function (int $dev, int $ms) use ($tx, $shop, $machine): void {
            $tx->insert('INSERT INTO readings (device_id, ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on)
                         VALUES (?, ?, ?, ?, 2.0, 230.0, 0.01, 1)', [$dev, $ms, $shop, $machine]);
        };
        // Two Rust hours (only the last counts), then the new server's hour and a bit more.
        $rustFrom = BC_RUST_END_MS - 2 * BC_HOUR_S * 1000;
        for ($s = 0; $s < 2 * BC_HOUR_S; $s++) {
            if (! in_array($s - BC_HOUR_S, $rustMissing, true)) {
                $insert($device, $rustFrom + $s * 1000 + 137);
            }
        }
        for ($s = 0; $s < BC_HOUR_S + 60; $s++) {
            if (! in_array($s, $newMissing, true)) {
                $insert($device, BC_NEW_START_MS + $s * 1000 + 412);
            }
            $insert($other, BC_NEW_START_MS + $s * 1000 + 5);
        }
        foreach ($gaps as [$from, $to]) {
            $tx->insert("INSERT INTO events (shop_id, device_id, machine_id, kind, cause, started_ms, ended_ms)
                         VALUES (?, ?, ?, 'gap', 'plug_unreachable', ?, ?)", [$shop, $device, $machine, $from, $to]);
        }
    });

    return $device;
}

/** @return array{0: int, 1: string} */
function bcRun(array $args): array
{
    $out = new BufferedOutput;
    $code = Artisan::call('wattlark:bench-compare', $args, $out);

    return [$code, $out->fetch()];
}

test('f006_us1_as2_new_hour_covers_as_many_seconds_and_misses_only_inside_gaps', function () {
    // Rust missed 4 seconds; the new server missed 3, all inside one recorded gap.
    $device = bcBench($this, [10, 11, 500, 3000], [100, 101, 102],
        [[BC_NEW_START_MS + 100_000, BC_NEW_START_MS + 102_900]]);

    [$code, $out] = bcRun(['--device' => $device]);

    expect($code)->toBe(0, $out)
        ->and($out)->toContain('Rust server: 3596 of 3600 s')
        ->and($out)->toContain('new server: 3597 of 3600 s')
        ->and($out)->toContain('missing outside a gap: 0 s');
});

test('f006_us1_as2_fewer_covered_seconds_than_rust_fails', function () {
    // Every miss of the new server is inside a gap, but it covers fewer seconds than Rust did.
    $device = bcBench($this, [7], [200, 201, 202, 203], [[BC_NEW_START_MS + 200_000, null]]);

    [$code, $out] = bcRun(['--device' => $device]);

    expect($code)->toBe(1, $out)
        ->and($out)->toContain('Rust server: 3599 of 3600 s')
        ->and($out)->toContain('new server: 3596 of 3600 s')
        ->and($out)->toContain('missing outside a gap: 0 s');
});

test('f006_us1_as2_a_missing_second_outside_a_gap_fails', function () {
    // More seconds than Rust, but second 2000 of the new hour has no reading and no gap; the gap
    // that ends just before it does not explain it.
    $device = bcBench($this, [1, 2, 3], [5, 2000], [
        [BC_NEW_START_MS + 4_500, BC_NEW_START_MS + 5_200],
        [BC_NEW_START_MS + 1_990_000, BC_NEW_START_MS + 2_000_000],
    ]);

    [$code, $out] = bcRun(['--device' => $device]);

    $second = gmdate('Y-m-d\TH:i:s\Z', intdiv(BC_NEW_START_MS, 1000) + 2000);
    expect($code)->toBe(1, $out)
        ->and($out)->toContain('Rust server: 3597 of 3600 s')
        ->and($out)->toContain('new server: 3598 of 3600 s')
        ->and($out)->toContain('missing outside a gap: 1 s')
        ->and($out)->toContain($second);
});

test('bench_compare_refuses_bad_input', function (array $args, string $why) {
    bcBench($this, [], []);
    [$code, $out] = bcRun($args);
    expect($code)->toBe(1)->and($out)->toContain($why);
})->with([
    'no device' => [[], '--device'],
    'not a number' => [['--device' => 'x'], '--device'],
    'unknown device' => [['--device' => 999], 'no device 999'],
    'bad hours' => [['--device' => 1, '--hours' => '0'], '--hours'],
    'fractional hours' => [['--device' => 1, '--hours' => '1.5'], '--hours'],
]);

test('bench_compare_needs_a_run_of_the_new_server', function () {
    $shop = $this->storeShop();
    $device = $this->storeDevice($shop, $this->storeAccount($shop), 'AA:BB:CC:DD:EE:03');
    [$code, $out] = bcRun(['--device' => $device]);
    expect($code)->toBe(1)->and($out)->toContain('the new server has not run');
});
