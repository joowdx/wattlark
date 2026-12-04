<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Clock\Clock;
use App\Domain\Reading;
use App\Domain\ReadingSummary;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Support\Facades\Log;
use Throwable;

use function Amp\async;

/**
 * Retention (port of `retention.rs`, FR-020): raw readings older than {@see RAW_KEPT_MS} are
 * replaced by per-minute summaries, one device-hour per transaction. Runs at startup and then
 * every {@see RETENTION_EVERY_MS} of monotonic time.
 */
final class Retention
{
    public const int RETENTION_EVERY_MS = 86_400_000;

    /** api/readings.rs `RAW_KEPT_MS`: raw readings are kept 365 days. */
    public const int RAW_KEPT_MS = 365 * 86_400_000;

    private const int CHUNK_MS = 3_600_000;

    private const string COLS = 'ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on';

    private bool $stopped = false;

    public function __construct(private readonly Store $store, private readonly Clock $clock) {}

    public static function runOnce(Store $store, int $nowMs): RetentionReport
    {
        $db = $store->reader();
        $cutoff = ReadingSummary::minuteOf($nowMs - self::RAW_KEPT_MS);
        $devices = array_map(
            static fn (object $r): int => (int) $r->device_id,
            $db->select('SELECT DISTINCT device_id FROM readings WHERE ts_ms < ?', [$cutoff], false),
        );
        $minutes = 0;
        $deleted = 0;
        foreach ($devices as $device) {
            while (true) {
                $first = $db->selectOne(
                    'SELECT min(ts_ms) AS first FROM readings WHERE device_id = ? AND ts_ms < ?',
                    [$device, $cutoff],
                    false,
                )?->first;
                if ($first === null) {
                    break;
                }
                $from = ReadingSummary::minuteOf((int) $first);
                $to = min($from + self::CHUNK_MS, $cutoff);
                $r = self::chunk($store, $device, $from, $to);
                $minutes += $r->minutes;
                $deleted += $r->deleted;
            }
        }

        return new RetentionReport($minutes, $deleted);
    }

    public function start(): void
    {
        async(function (): void {
            while (! $this->stopped) {
                try {
                    $r = self::runOnce($this->store, $this->clock->wallMs());
                    if ($r->deleted > 0) {
                        Log::info('retention', ['minutes' => $r->minutes, 'deleted' => $r->deleted]);
                    }
                } catch (Throwable $e) {
                    Log::warning('retention failed', ['error' => $e->getMessage()]);
                }
                $this->clock->sleep(self::RETENTION_EVERY_MS);
            }
        });
    }

    public function stop(): void
    {
        $this->stopped = true;
    }

    private static function chunk(Store $store, int $device, int $from, int $to): RetentionReport
    {
        $db = $store->reader();
        $cols = self::COLS;
        $rows = $db->select(
            "SELECT {$cols} FROM readings WHERE device_id = ? AND ts_ms >= ? AND ts_ms < ? ORDER BY ts_ms",
            [$device, $from, $to],
            false,
        );
        $prev = $db->selectOne(
            "SELECT {$cols} FROM readings WHERE device_id = ? AND ts_ms < ? ORDER BY ts_ms DESC LIMIT 1",
            [$device, $from],
            false,
        );
        $next = $db->selectOne(
            "SELECT {$cols} FROM readings WHERE device_id = ? AND ts_ms >= ? ORDER BY ts_ms LIMIT 1",
            [$device, $to],
            false,
        );
        /** @var array<int, list<object>> $minutes */
        $minutes = [];
        foreach ($rows as $r) {
            $minutes[ReadingSummary::minuteOf((int) $r->ts_ms)][] = $r;
        }
        ksort($minutes);
        $groups = array_map(null, array_keys($minutes), array_values($minutes));

        return $store->transaction(function (ConnectionInterface $tx) use ($groups, $prev, $next, $device, $from, $to): RetentionReport {
            $done = 0;
            foreach ($groups as $i => [$minute, $group]) {
                $before = $i === 0
                    ? ($prev === null ? null : self::reading($prev))
                    : self::reading($groups[$i - 1][1][array_key_last($groups[$i - 1][1])]);
                $after = isset($groups[$i + 1])
                    ? self::reading($groups[$i + 1][1][0])
                    : ($next === null ? null : self::reading($next));
                $s = ReadingSummary::summarise($minute, $before, array_map(self::reading(...), $group), $after);
                if ($s === null) {
                    continue;
                }
                $head = $group[0];
                $done += $tx->affectingStatement(
                    'INSERT OR IGNORE INTO readings_minute (device_id, minute_ms, shop_id, machine_id,
                         samples, power_avg_w, power_min_w, power_max_w, voltage_avg_v, current_avg_a,
                         energy_wh, relay_off_any)
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)',
                    [
                        $device, $s->minuteMs, (int) $head->shop_id,
                        $head->machine_id === null ? null : (int) $head->machine_id,
                        $s->samples, $s->powerAvgW, $s->powerMinW, $s->powerMaxW, $s->voltageAvgV,
                        $s->currentAvgA, $s->energyWh, (int) $s->relayOffAny,
                    ],
                );
            }
            $deleted = $tx->delete(
                'DELETE FROM readings WHERE device_id = ? AND ts_ms >= ? AND ts_ms < ?',
                [$device, $from, $to],
            );

            return new RetentionReport($done, $deleted);
        });
    }

    private static function reading(object $r): Reading
    {
        return new Reading(
            (int) $r->ts_ms,
            (float) $r->power_w,
            $r->voltage_v === null ? null : (float) $r->voltage_v,
            $r->current_a === null ? null : (float) $r->current_a,
            (bool) $r->relay_on,
            null,
        );
    }
}
