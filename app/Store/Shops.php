<?php

declare(strict_types=1);

namespace App\Store;

use DateTimeZone;
use Illuminate\Database\ConnectionInterface;
use LogicException;

/** Shops (`store/shops.rs`, data-model.md shops). */
final class Shops
{
    /** `GAP_THRESHOLD_RANGE`, inclusive. */
    public const int GAP_THRESHOLD_MIN = 5;

    public const int GAP_THRESHOLD_MAX = 300;

    private const string COLS = 'id, name, time_zone, gap_threshold_s';

    /** Null when the name is fine: non-blank and at most 100 characters (untrimmed, as Rust). */
    public static function checkName(string $name): ?ShopInvalid
    {
        return Store::trim($name) === '' || mb_strlen($name, 'UTF-8') > 100 ? ShopInvalid::Name : null;
    }

    /** IANA zone names only (Rust parses with chrono-tz, case-sensitively). */
    public static function checkTimeZone(string $tz): ?ShopInvalid
    {
        static $zones = null;
        $zones ??= array_flip(DateTimeZone::listIdentifiers(DateTimeZone::ALL_WITH_BC));

        return isset($zones[$tz]) ? null : ShopInvalid::TimeZone;
    }

    public static function checkGapThreshold(int $s): ?ShopInvalid
    {
        return $s >= self::GAP_THRESHOLD_MIN && $s <= self::GAP_THRESHOLD_MAX ? null : ShopInvalid::GapThreshold;
    }

    /** @return list<Shop> */
    public static function list(ConnectionInterface $db): array
    {
        return array_map(Shop::fromRow(...), $db->select('SELECT '.self::COLS.' FROM shops ORDER BY id'));
    }

    public static function get(ConnectionInterface $db, int $id): ?Shop
    {
        $r = $db->selectOne('SELECT '.self::COLS.' FROM shops WHERE id = ?', [$id], false);

        return $r === null ? null : Shop::fromRow($r);
    }

    public static function create(ConnectionInterface $db, string $name, string $timeZone, int $nowMs): Shop
    {
        $id = Store::insertId($db, 'INSERT INTO shops (name, time_zone, created_ms) VALUES (?, ?, ?)', [Store::trim($name), $timeZone, $nowMs]);

        return self::get($db, $id) ?? throw new LogicException('just inserted');
    }

    public static function update(
        ConnectionInterface $db,
        int $id,
        ?string $name,
        ?string $timeZone,
        ?int $gapThresholdS,
    ): ?Shop {
        $db->update(
            'UPDATE shops SET name = coalesce(?, name), time_zone = coalesce(?, time_zone),
               gap_threshold_s = coalesce(?, gap_threshold_s) WHERE id = ?',
            [$name === null ? null : Store::trim($name), $timeZone, $gapThresholdS, $id],
        );

        return self::get($db, $id);
    }
}
