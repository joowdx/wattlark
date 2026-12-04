<?php

declare(strict_types=1);

namespace App\Domain;

/**
 * One minute of a device's readings (data-model.md readings_minute), kept forever once the raw
 * readings are pruned (FR-020). Port of Rust's `reading::MinuteSummary`.
 */
final readonly class ReadingSummary
{
    public const int MINUTE_MS = 60_000;

    /**
     * Readings further apart than this are a gap: no energy is integrated across them (the gap
     * threshold, FR-022).
     */
    public const int MAX_SEGMENT_MS = 10_000;

    /** @param float $energyWh trapezoidal integral of power over the minute, in Wh */
    public function __construct(
        public int $minuteMs,
        public int $samples,
        public float $powerAvgW,
        public float $powerMinW,
        public float $powerMaxW,
        public ?float $voltageAvgV,
        public ?float $currentAvgA,
        public float $energyWh,
        public bool $relayOffAny,
    ) {}

    /** Start of the minute that holds $tsMs (Euclidean division, so pre-1970 floors too). */
    public static function minuteOf(int $tsMs): int
    {
        $q = intdiv($tsMs, self::MINUTE_MS);
        if ($tsMs % self::MINUTE_MS < 0) {
            $q--;
        }

        return $q * self::MINUTE_MS;
    }

    /**
     * Summarises $readings (time order, all inside the minute starting at $minuteMs). $prev and
     * $next are the device's readings just before and after the minute, if any: the segments
     * that cross the minute's edges are split at the boundary, so the minutes of a series add up
     * to the series' whole trapezoidal energy. Null when $readings is empty or holds a reading
     * outside the minute.
     *
     * @param  list<Reading>  $readings
     */
    public static function summarise(int $minuteMs, ?Reading $prev, array $readings, ?Reading $next): ?self
    {
        $end = $minuteMs + self::MINUTE_MS;
        if ($readings === []) {
            return null;
        }
        foreach ($readings as $r) {
            if ($r->tsMs < $minuteMs || $r->tsMs >= $end) {
                return null;
            }
        }

        $points = $readings;
        if ($prev !== null && $prev->tsMs < $minuteMs) {
            array_unshift($points, $prev);
        }
        if ($next !== null && $next->tsMs >= $end) {
            $points[] = $next;
        }
        $energyWs = 0.0;
        $last = null;
        foreach ($points as $p) {
            if ($last !== null) {
                $energyWs += self::segmentWs($last, $p, $minuteMs, $end);
            }
            $last = $p;
        }

        $sum = 0.0;
        $min = INF;
        $max = -INF;
        $relayOffAny = false;
        foreach ($readings as $r) {
            $sum += $r->powerW;
            $min = min($min, $r->powerW);
            $max = max($max, $r->powerW);
            $relayOffAny = $relayOffAny || ! $r->relayOn;
        }

        return new self(
            minuteMs: $minuteMs,
            samples: count($readings),
            powerAvgW: $sum / (float) count($readings),
            powerMinW: $min,
            powerMaxW: $max,
            voltageAvgV: self::avg(array_map(static fn (Reading $r) => $r->voltageV, $readings)),
            currentAvgA: self::avg(array_map(static fn (Reading $r) => $r->currentA, $readings)),
            energyWh: $energyWs / 3600.0,
            relayOffAny: $relayOffAny,
        );
    }

    /**
     * Mean of the values present, in order; null when none are.
     *
     * @param  list<float|null>  $values
     */
    private static function avg(array $values): ?float
    {
        $sum = 0.0;
        $n = 0;
        foreach ($values as $v) {
            if ($v !== null) {
                $sum += $v;
                $n++;
            }
        }

        return $n === 0 ? null : $sum / (float) $n;
    }

    /** Energy (W·s) of the linear segment a→b that lies inside [from, to). */
    private static function segmentWs(Reading $a, Reading $b, int $from, int $to): float
    {
        $dt = $b->tsMs - $a->tsMs;
        if ($dt <= 0 || $dt > self::MAX_SEGMENT_MS) {
            return 0.0;
        }
        $s = max($a->tsMs, $from);
        $e = min($b->tsMs, $to);
        if ($e <= $s) {
            return 0.0;
        }
        $at = static fn (int $t): float => $a->powerW + ($b->powerW - $a->powerW) * (float) ($t - $a->tsMs) / (float) $dt;

        return ($at($s) + $at($e)) / 2.0 * (float) ($e - $s) / 1000.0;
    }
}
