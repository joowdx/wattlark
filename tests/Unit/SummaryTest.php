<?php

declare(strict_types=1);

// T061: minute summaries (data-model.md readings_minute).
// Ported from crates/wattlark-core/tests/summary.rs.

use App\Domain\Reading;
use App\Domain\ReadingSummary;

const SUM_M = 1_700_000_040_000; // a minute boundary

function sumR(int $ts, float $w, bool $relayOn = true): Reading
{
    return new Reading($ts, $w, 230.0, $w / 230.0, $relayOn, null);
}

function sumClose(float $a, float $b): bool
{
    return abs($a - $b) < 1e-9;
}

test('minute_ms_is_a_minute', function () {
    expect(ReadingSummary::MINUTE_MS)->toBe(60_000)
        ->and(SUM_M % ReadingSummary::MINUTE_MS)->toBe(0);
});

test('avg_min_max_and_samples', function () {
    $rs = [];
    foreach ([10.0, 30.0, 20.0, 40.0] as $i => $w) {
        $rs[] = sumR(SUM_M + $i * 1000, $w);
    }
    $s = ReadingSummary::summarise(SUM_M, null, $rs, null);
    expect($s->minuteMs)->toBe(SUM_M)
        ->and($s->samples)->toBe(4)
        ->and(sumClose($s->powerAvgW, 25.0))->toBeTrue()
        ->and($s->powerMinW)->toBe(10.0)
        ->and($s->powerMaxW)->toBe(40.0)
        ->and(sumClose($s->voltageAvgV, 230.0))->toBeTrue()
        ->and(sumClose($s->currentAvgA, 25.0 / 230.0))->toBeTrue()
        ->and($s->relayOffAny)->toBeFalse();
});

test('energy_is_trapezoidal_inside_the_minute', function () {
    // 0 W to 3600 W over 2 s, linear: area = 3600 W·s = 1 Wh.
    $rs = [sumR(SUM_M, 0.0), sumR(SUM_M + 1000, 1800.0), sumR(SUM_M + 2000, 3600.0)];
    $s = ReadingSummary::summarise(SUM_M, null, $rs, null);
    expect(sumClose($s->energyWh, 1.0))->toBeTrue((string) $s->energyWh);
});

test('energy_across_the_minute_edges_is_split_at_the_boundary', function () {
    // A steady 3600 W sampled each second from M-1 s to M+60 s: exactly 60 Wh in the minute.
    $all = [];
    for ($i = -1; $i <= 60; $i++) {
        $all[] = sumR(SUM_M + $i * 1000, 3600.0);
    }
    $prev = $all[0];
    $inside = array_slice($all, 1, 60);
    $next = $all[61];
    expect($inside[0]->tsMs)->toBe(SUM_M)
        ->and($next->tsMs)->toBe(SUM_M + ReadingSummary::MINUTE_MS);
    $s = ReadingSummary::summarise(SUM_M, $prev, $inside, $next);
    expect(sumClose($s->energyWh, 60.0))->toBeTrue((string) $s->energyWh);

    // Samples off the boundary: the segment that crosses it is cut by linear interpolation.
    $prev = sumR(SUM_M - 500, 0.0);
    $first = sumR(SUM_M + 500, 7200.0);
    $s = ReadingSummary::summarise(SUM_M, $prev, [$first], null);
    // On [M, M+500]: power rises from 3600 to 7200 W → 0.5 s × 5400 W = 2700 W·s = 0.75 Wh.
    expect(sumClose($s->energyWh, 0.75))->toBeTrue((string) $s->energyWh);
});

test('consecutive_minutes_add_up_to_the_whole_series', function () {
    $series = [];
    for ($i = 0; $i < 180; $i++) {
        $series[] = sumR(SUM_M + $i * 1000 + 300, (float) (($i * 37) % 2000));
    }
    $whole = 0.0;
    for ($i = 0; $i + 1 < count($series); $i++) {
        [$a, $b] = [$series[$i], $series[$i + 1]];
        $whole += ($a->powerW + $b->powerW) / 2.0 * (float) ($b->tsMs - $a->tsMs) / 3_600_000.0;
    }
    $sum = 0.0;
    for ($k = 0; $k < 3; $k++) {
        $start = SUM_M + $k * ReadingSummary::MINUTE_MS;
        $end = $start + ReadingSummary::MINUTE_MS;
        $inside = array_values(array_filter($series, fn (Reading $x) => $x->tsMs >= $start && $x->tsMs < $end));
        $prev = null;
        foreach (array_reverse($series) as $x) {
            if ($x->tsMs < $start) {
                $prev = $x;
                break;
            }
        }
        $next = null;
        foreach ($series as $x) {
            if ($x->tsMs >= $end) {
                $next = $x;
                break;
            }
        }
        $sum += ReadingSummary::summarise($start, $prev, $inside, $next)->energyWh;
    }
    expect(abs($sum - $whole))->toBeLessThan(1e-6, "{$sum} vs {$whole}");
});

test('gaps_longer_than_the_threshold_are_not_integrated', function () {
    // 10 s apart is still metered; 11 s is a gap, so no energy is invented across it.
    $rs = [sumR(SUM_M, 3600.0), sumR(SUM_M + ReadingSummary::MAX_SEGMENT_MS, 3600.0)];
    $s = ReadingSummary::summarise(SUM_M, null, $rs, null);
    expect(sumClose($s->energyWh, 10.0))->toBeTrue((string) $s->energyWh);
    $rs = [sumR(SUM_M, 3600.0), sumR(SUM_M + ReadingSummary::MAX_SEGMENT_MS + 1000, 3600.0)];
    $s = ReadingSummary::summarise(SUM_M, null, $rs, null);
    expect($s->energyWh)->toBe(0.0);
    $prev = sumR(SUM_M - 30_000, 3600.0);
    $s = ReadingSummary::summarise(SUM_M, $prev, [sumR(SUM_M + 1000, 3600.0)], null);
    expect($s->energyWh)->toBe(0.0);
});

test('relay_off_any', function () {
    $off = sumR(SUM_M + 1000, 0.0, relayOn: false);
    $s = ReadingSummary::summarise(SUM_M, null, [sumR(SUM_M, 5.0), $off], null);
    expect($s->relayOffAny)->toBeTrue();
});

test('missing_voltage_and_current', function () {
    $bare = fn (int $ts, float $w): Reading => new Reading($ts, $w, null, null, true, null);
    $s = ReadingSummary::summarise(SUM_M, null, [$bare(SUM_M, 1.0), $bare(SUM_M + 1000, 3.0)], null);
    expect($s->voltageAvgV)->toBeNull()
        ->and($s->currentAvgA)->toBeNull();
    // Averages cover only the readings that have the value.
    $s = ReadingSummary::summarise(
        SUM_M,
        null,
        [$bare(SUM_M, 1.0), sumR(SUM_M + 1000, 460.0), $bare(SUM_M + 2000, 3.0)],
        null,
    );
    expect(sumClose($s->voltageAvgV, 230.0))->toBeTrue()
        ->and(sumClose($s->currentAvgA, 2.0))->toBeTrue()
        ->and($s->samples)->toBe(3);
});

test('empty_or_foreign_readings_give_no_summary', function () {
    expect(ReadingSummary::summarise(SUM_M, null, [], null))->toBeNull()
        ->and(ReadingSummary::summarise(SUM_M, null, [sumR(SUM_M + ReadingSummary::MINUTE_MS, 1.0)], null))->toBeNull()
        ->and(ReadingSummary::summarise(SUM_M, null, [sumR(SUM_M - 1, 1.0)], null))->toBeNull();
});

test('minute_of', function () {
    expect(ReadingSummary::minuteOf(SUM_M + 59_999))->toBe(SUM_M)
        ->and(ReadingSummary::minuteOf(SUM_M))->toBe(SUM_M)
        ->and(ReadingSummary::minuteOf(SUM_M - 1))->toBe(SUM_M - ReadingSummary::MINUTE_MS);
});
