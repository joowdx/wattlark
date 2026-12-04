<?php

declare(strict_types=1);

namespace App\Store;

use App\Domain\Mac;
use Illuminate\Database\ConnectionInterface;

/** Devices (`store/devices.rs`). A device is its MAC; the IP is only where it was last seen. */
final class Devices
{
    private const string SELECT = 'SELECT d.id, d.shop_id, d.mac, d.driver, d.model, d.account_id, d.last_ip,
    d.enabled, md.machine_id
    FROM devices d
    LEFT JOIN machine_devices md ON md.device_id = d.id AND md.to_ms IS NULL';

    /** @return list<Device> */
    public static function list(ConnectionInterface $db, int $shopId): array
    {
        return array_map(Device::fromRow(...), $db->select(self::SELECT.' WHERE d.shop_id = ? ORDER BY d.id', [$shopId]));
    }

    public static function get(ConnectionInterface $db, int $id): ?Device
    {
        $r = $db->selectOne(self::SELECT.' WHERE d.id = ?', [$id], false);

        return $r === null ? null : Device::fromRow($r);
    }

    public static function byMac(ConnectionInterface $db, Mac $mac): ?Device
    {
        $r = $db->selectOne(self::SELECT.' WHERE d.mac = ?', [(string) $mac], false);

        return $r === null ? null : Device::fromRow($r);
    }

    /** @return list<int> */
    public static function idsForAccount(ConnectionInterface $db, int $accountId): array
    {
        return array_map(static fn (object $r): int => (int) $r->id, $db->select('SELECT id FROM devices WHERE account_id = ?', [$accountId]));
    }

    /** @return list<int> */
    public static function enabledIds(ConnectionInterface $db): array
    {
        return array_map(static fn (object $r): int => (int) $r->id, $db->select('SELECT id FROM devices WHERE enabled = 1 ORDER BY id'));
    }

    /**
     * Inserts the device. MAC uniqueness (any shop) and the account's shop are enforced by the
     * schema; callers check them first to answer with the right error.
     */
    public static function create(ConnectionInterface $db, NewDevice $d, int $nowMs): int
    {
        return Store::insertId(
            $db,
            'INSERT INTO devices (shop_id, mac, driver, account_id, model, last_ip, created_ms)
             VALUES (?, ?, ?, ?, ?, ?, ?)',
            [$d->shop, (string) $d->mac, $d->driver, $d->account, $d->model, $d->ip, $nowMs],
        );
    }

    public static function setLastIp(ConnectionInterface $db, int $id, string $ip): void
    {
        $db->update('UPDATE devices SET last_ip = ? WHERE id = ?', [$ip, $id]);
    }

    /** Fills a NULL model; returns false when the model was already set. */
    public static function fillModel(ConnectionInterface $db, int $id, string $model): bool
    {
        return $db->update('UPDATE devices SET model = ? WHERE id = ? AND model IS NULL', [$model, $id]) === 1;
    }

    public static function setEnabled(ConnectionInterface $db, int $id, bool $enabled): void
    {
        $db->update('UPDATE devices SET enabled = ? WHERE id = ?', [(int) $enabled, $id]);
    }
}
