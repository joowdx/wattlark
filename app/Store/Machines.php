<?php

declare(strict_types=1);

namespace App\Store;

use Illuminate\Database\ConnectionInterface;
use LogicException;

/** Machines and the machine–device assignment history (`store/machines.rs`). */
final class Machines
{
    public const array KINDS = ['washer', 'dryer'];

    private const string SELECT = 'SELECT m.id, m.shop_id, m.name, m.kind, m.active, md.device_id
    FROM machines m
    LEFT JOIN machine_devices md ON md.machine_id = m.id AND md.to_ms IS NULL';

    /** @return list<Machine> */
    public static function list(ConnectionInterface $db, int $shopId): array
    {
        return array_map(Machine::fromRow(...), $db->select(self::SELECT.' WHERE m.shop_id = ? ORDER BY m.id', [$shopId]));
    }

    public static function get(ConnectionInterface $db, int $id): ?Machine
    {
        $r = $db->selectOne(self::SELECT.' WHERE m.id = ?', [$id], false);

        return $r === null ? null : Machine::fromRow($r);
    }

    public static function create(ConnectionInterface $db, int $shopId, string $name, string $kind): Machine
    {
        $id = Store::insertId($db, 'INSERT INTO machines (shop_id, name, kind) VALUES (?, ?, ?)', [$shopId, Store::trim($name), $kind]);

        return self::get($db, $id) ?? throw new LogicException('just inserted');
    }

    public static function update(ConnectionInterface $db, int $id, ?string $name, ?bool $active): ?Machine
    {
        $db->update(
            'UPDATE machines SET name = coalesce(?, name), active = coalesce(?, active) WHERE id = ?',
            [$name === null ? null : Store::trim($name), $active === null ? null : (int) $active, $id],
        );

        return self::get($db, $id);
    }

    /**
     * The open assignment of a device, if any: [row id, machine id].
     *
     * @return array{int, int}|null
     */
    public static function openForDevice(ConnectionInterface $db, int $deviceId): ?array
    {
        $r = $db->selectOne('SELECT id, machine_id FROM machine_devices WHERE device_id = ? AND to_ms IS NULL', [$deviceId], false);

        return $r === null ? null : [(int) $r->id, (int) $r->machine_id];
    }

    /**
     * The open assignment of a machine, if any: [row id, device id].
     *
     * @return array{int, int}|null
     */
    public static function openForMachine(ConnectionInterface $db, int $machineId): ?array
    {
        $r = $db->selectOne('SELECT id, device_id FROM machine_devices WHERE machine_id = ? AND to_ms IS NULL', [$machineId], false);

        return $r === null ? null : [(int) $r->id, (int) $r->device_id];
    }

    /** Closes an open assignment row at `$nowMs`. */
    public static function close(ConnectionInterface $db, int $row, int $nowMs): void
    {
        $db->update('UPDATE machine_devices SET to_ms = ? WHERE id = ? AND to_ms IS NULL', [$nowMs, $row]);
    }

    /** Opens an assignment row; returns its id. Callers close any open row first. */
    public static function open(ConnectionInterface $db, int $shopId, int $machineId, int $deviceId, int $nowMs): int
    {
        return Store::insertId(
            $db,
            'INSERT INTO machine_devices (shop_id, machine_id, device_id, from_ms) VALUES (?, ?, ?, ?)',
            [$shopId, $machineId, $deviceId, $nowMs],
        );
    }
}
