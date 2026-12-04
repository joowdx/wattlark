<?php

declare(strict_types=1);

namespace App\Support;

use DateTimeImmutable;
use DateTimeZone;

/** Shop-local dates to instants (Rust `ui::time`), for the events filter. */
final class ShopTime
{
    /**
     * A `YYYY-MM-DD` date, or null if it is not one. Like chrono's `%Y-%m-%d`, the month and day
     * may be one digit.
     */
    public static function date(string $v): ?string
    {
        if (preg_match('/^(\d{4})-(\d{1,2})-(\d{1,2})$/', $v, $m) !== 1 || ! checkdate((int) $m[2], (int) $m[3], (int) $m[1])) {
            return null;
        }

        return sprintf('%04d-%02d-%02d', $m[1], $m[2], $m[3]);
    }

    /**
     * The first instant of `$date` in `$tz`. A midnight that falls twice resolves to the earlier
     * instant; one skipped by a DST change resolves to the first valid local time after it.
     */
    public static function localMidnightMs(string $date, string $tz): int
    {
        $t = new DateTimeImmutable("{$date} 00:00:00", new DateTimeZone($tz));

        return $t->getTimestamp() * 1000;
    }

    /**
     * `[from, to]` as local dates, both inclusive, to `[from_ms, to_ms)`.
     *
     * @return array{0: ?int, 1: ?int}
     */
    public static function localDateRangeMs(?string $from, ?string $to, string $tz): array
    {
        $next = $to === null ? null : (new DateTimeImmutable($to, new DateTimeZone('UTC')))->modify('+1 day')->format('Y-m-d');

        return [
            $from === null ? null : self::localMidnightMs($from, $tz),
            $next === null ? null : self::localMidnightMs($next, $tz),
        ];
    }
}
