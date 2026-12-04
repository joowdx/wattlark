<?php

declare(strict_types=1);

namespace App\Actions;

use Illuminate\Database\ConnectionInterface;

/**
 * Port of `retention::estimate`: readings of the last day, measured over at least an hour, at 96
 * bytes each, against the free space. The keys are in serde order (`Storage` declaration order);
 * `/api/health` sorts them.
 */
final class StorageEstimate
{
    public const int READING_BYTES = 96;

    public const int LOW_DAYS = 7;

    private const int DAY_MS = 86_400_000;

    private const int MIN_SPAN_MS = 3_600_000;

    /** @return array{free_bytes: ?int, bytes_per_day: int, days_left: ?float, low: bool} */
    public static function estimate(ConnectionInterface $db, FreeSpace $free, int $nowMs): array
    {
        $r = $db->selectOne(
            'SELECT count(*) AS n, min(r.ts_ms) AS first FROM devices d
             JOIN readings r ON r.device_id = d.id AND r.ts_ms >= ?',
            [$nowMs - self::DAY_MS],
        );
        $n = max(0, (int) $r->n);
        $span = $r->first === null ? self::DAY_MS : max(self::MIN_SPAN_MS, min(self::DAY_MS, $nowMs - (int) $r->first));
        $bytesPerDay = intdiv($n * self::READING_BYTES * self::DAY_MS, $span);
        $freeBytes = $free->freeBytes();

        return [
            'free_bytes' => $freeBytes,
            'bytes_per_day' => $bytesPerDay,
            'days_left' => $freeBytes !== null && $bytesPerDay > 0 ? $freeBytes / $bytesPerDay : null,
            'low' => $freeBytes !== null && $freeBytes < self::LOW_DAYS * $bytesPerDay,
        ];
    }
}
