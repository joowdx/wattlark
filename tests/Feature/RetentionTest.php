<?php

// T039 (Rust tests/retention.rs, T062): retention (FR-020). Raw readings older than 365 days are
// replaced by minute summaries; younger readings are untouched; summaries are never deleted.

use App\Domain\ReadingSummary;
use App\Http\Controllers\Api\ReadingsController;
use App\Recorder\Retention;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Database\QueryException;

use function Amp\delay;

const RT_DAY_MS = 86_400_000;

/** Inserts one reading per second for `$secs` seconds from `$from`, at `$w` watts. */
function rtInsertSeries(object $f, int $from, int $secs, float $w): void
{
    test()->recStore()->transaction(function (ConnectionInterface $tx) use ($f, $from, $secs, $w): void {
        for ($i = 0; $i < $secs; $i++) {
            $tx->insert(
                'INSERT INTO readings (device_id, ts_ms, shop_id, machine_id, power_w, voltage_v,
                                       current_a, relay_on)
                 VALUES (?, ?, ?, ?, ?, 230.0, ?, ?)',
                [$f->device, $from + $i * 1000, $f->shop, $f->machine, $w, $w / 230.0, $i !== 5 ? 1 : 0],
            );
        }
    });
}

function rtCountBetween(int $device, int $from, int $to): int
{
    return test()->scalar(
        'SELECT count(*) FROM readings WHERE device_id = ? AND ts_ms >= ? AND ts_ms < ?',
        [$device, $from, $to],
    );
}

/** Polls (real time, 5 s cap) until `$f` holds, running the event loop meanwhile. */
function rtWaitUntil(callable $f): void
{
    $deadline = hrtime(true) + 5_000_000_000;
    while (! $f()) {
        expect(hrtime(true))->toBeLessThan($deadline, 'timed out');
        delay(0.005);
    }
}

test('old_readings_are_summarised_then_deleted', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $now = $this->now();
    // Three full minutes 400 days ago at 3600 W, and two minutes 364 days ago.
    $old = intdiv($now - 400 * RT_DAY_MS, ReadingSummary::MINUTE_MS) * ReadingSummary::MINUTE_MS;
    $young = intdiv($now - 364 * RT_DAY_MS, ReadingSummary::MINUTE_MS) * ReadingSummary::MINUTE_MS;
    rtInsertSeries($f, $old, 180, 3600.0);
    rtInsertSeries($f, $young, 120, 100.0);
    $recent = $this->countRows('readings') - 300;
    expect($recent)->toBeGreaterThan(0);

    $r = Retention::runOnce($this->recStore(), $now);
    expect($r->minutes)->toBe(3)->and($r->deleted)->toBe(180);

    expect(rtCountBetween($f->device, 0, $now - ReadingsController::RAW_KEPT_MS))->toBe(0);
    expect(rtCountBetween($f->device, $young, $young + 120_000))->toBe(120);
    expect($this->countRows('readings'))->toBe(120 + $recent);

    $rows = $this->recStore()->reader()->select(
        'SELECT minute_ms, shop_id, machine_id, samples, power_avg_w, power_min_w,
                power_max_w, energy_wh, relay_off_any
         FROM readings_minute WHERE device_id = ? ORDER BY minute_ms',
        [$f->device],
    );
    expect($rows)->toHaveCount(3);
    foreach ($rows as $k => $row) {
        expect((int) $row->minute_ms)->toBe($old + $k * ReadingSummary::MINUTE_MS);
        expect([(int) $row->shop_id, $row->machine_id === null ? null : (int) $row->machine_id])->toBe([$f->shop, $f->machine]);
        expect((int) $row->samples)->toBe(60);
        expect([(float) $row->power_avg_w, (float) $row->power_min_w, (float) $row->power_max_w])->toBe([3600.0, 3600.0, 3600.0]);
        // Steady 3600 W: 1 Wh per second; the last minute has no reading after it.
        $expect = $k === 2 ? 59.0 : 60.0;
        expect(abs((float) $row->energy_wh - $expect))->toBeLessThan(1e-9, "minute $k: {$row->energy_wh}");
        expect((bool) $row->relay_off_any)->toBe($k === 0, 'the relay was off once, in the first minute');
    }

    // The API serves the summaries for that range.
    $res = $this->apiGet(sprintf('/api/readings?device_id=%d&from_ms=%d&to_ms=%d', $f->device, $old, $old + 3 * ReadingSummary::MINUTE_MS));
    expect($res->json())->toBeArray()->toHaveCount(3, $res->getContent());
    expect($res->json('0.samples'))->toBe(60);

    // A second run has nothing to do.
    $r = Retention::runOnce($this->recStore(), $now);
    expect([$r->minutes, $r->deleted])->toBe([0, 0]);

    // Summaries are never deleted, and younger readings cannot be deleted.
    $w = $this->recStore()->writer();
    expect(fn () => $w->delete('DELETE FROM readings_minute'))->toThrow(QueryException::class);
    expect(fn () => $w->delete('DELETE FROM readings WHERE ts_ms = ?', [$young]))->toThrow(QueryException::class);
    expect($this->countRows('readings_minute'))->toBe(3);
});

test('retention_runs_at_startup_and_daily', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $now = $this->now();
    $old = intdiv($now - 366 * RT_DAY_MS, ReadingSummary::MINUTE_MS) * ReadingSummary::MINUTE_MS;
    rtInsertSeries($f, $old, 60, 50.0);

    // Startup run.
    $this->restart();
    rtWaitUntil(fn () => $this->countRows('readings_minute') === 1);
    expect(rtCountBetween($f->device, $old, $old + ReadingSummary::MINUTE_MS))->toBe(0);

    // Old readings that arrive after the startup run (say, restored from a backup) are pruned by
    // the next daily run. (The database's delete guard uses the real clock, so the readings must
    // already be old in real time.)
    $next = $old + 10 * ReadingSummary::MINUTE_MS;
    rtInsertSeries($f, $next, 60, 50.0);
    delay(0.05);
    expect($this->countRows('readings_minute'))->toBe(1, 'not before a day has passed');
    $this->clock()->advance(RT_DAY_MS);
    rtWaitUntil(fn () => $this->countRows('readings_minute') === 2);
    expect(rtCountBetween($f->device, $next, $next + ReadingSummary::MINUTE_MS))->toBe(0);
});
