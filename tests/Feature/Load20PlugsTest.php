<?php

// T042: port of crates/wattlark-server/tests/load_20_plugs.rs (SC-002): with 20 plugs registered
// and 5 unreachable, every reachable plug still records in at least 95% of 2-second windows.
//
// Rust runs 10 minutes on a manual clock. This runs the real event loop on the system clock for
// 60 s, so it is in the `slow` group (`composer test` skips it; `pest --group=slow` runs it).

use App\Clock\Clock;
use App\Clock\SystemClock;
use App\Drivers\Fake\PlugState;
use App\Recorder\Recorder;
use Tests\Support\Constants;

use function Amp\delay;

const LOAD_PLUGS = 20;
const LOAD_UNREACHABLE = 5;
const LOAD_SECS = 60;
const LOAD_WINDOW_MS = 2_000;

test('sc002_twenty_plugs_five_unreachable', function () {
    $shop = $this->storeShop();
    $account = $this->storeAccount($shop);
    $plugs = [];
    for ($i = 0; $i < LOAD_PLUGS; $i++) {
        $plugs[] = ['192.168.1.'.(100 + $i), sprintf('AA:BB:CC:00:00:%02X', $i + 1)];
    }
    $devices = [];
    foreach ($plugs as $i => [$ip, $mac]) {
        $this->recLan()->add($ip, new PlugState($mac, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD))
            ->set(function (PlugState $s): void {
                $s->powerW = 100.0;
            });
        $devices[] = $this->storeDevice($shop, $account, $mac, $this->storeMachine($shop, "Washer $i"), $ip);
    }

    // The fakes, but real time: the recorder's pollers sleep on the system clock.
    $this->bindRecorderFakes();
    $clock = new SystemClock;
    $this->app->instance(Clock::class, $clock);
    $recorder = $this->app->make(Recorder::class);
    $recorder->start();
    try {
        delay(3);
        foreach (array_slice($plugs, 0, LOAD_UNREACHABLE) as [$ip]) {
            $this->recLan()->remove($ip);
        }
        $start = $clock->wallMs();
        delay(LOAD_SECS);
    } finally {
        $recorder->shutdown();
    }
    $end = $start + LOAD_SECS * 1000;

    $windows = intdiv(LOAD_SECS * 1000, LOAD_WINDOW_MS);
    $need = intdiv($windows * 95 + 99, 100);
    $db = $this->recStore()->reader();
    foreach ($devices as $i => $device) {
        $filled = (int) $db->selectOne(
            'SELECT count(DISTINCT (ts_ms - ?) / ?) AS n FROM readings WHERE device_id = ? AND ts_ms >= ? AND ts_ms < ?',
            [$start, LOAD_WINDOW_MS, $device, $start, $end],
        )->n;
        if ($i < LOAD_UNREACHABLE) {
            // The tick at `start` itself may still have reached the plug.
            $late = (int) $db->selectOne('SELECT count(*) AS n FROM readings WHERE device_id = ? AND ts_ms > ?', [$device, $start])->n;
            expect($late)->toBe(0, "unreachable plug $i has readings ($filled windows)");
        } else {
            expect($filled)->toBeGreaterThanOrEqual($need, "plug $i: $filled of $windows windows (need $need)");
        }
    }
})->group('slow');
