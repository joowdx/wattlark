<?php

declare(strict_types=1);

namespace App\Store;

use App\Domain\Reading;
use Illuminate\Database\ConnectionInterface;

/** Readings (`store/readings.rs`, data-model.md readings). Inserted only by the writer. */
final class Readings
{
    /**
     * Inserts one reading tagged with its shop and the machine the device was assigned to at
     * `$r->tsMs` according to machine_devices (`from_ms <= ts < to_ms`), so a reading taken with
     * a stale poller configuration is still attributed correctly. A second reading for the same
     * device and millisecond is ignored.
     */
    public static function insert(ConnectionInterface $db, int $deviceId, int $shopId, Reading $r): void
    {
        $db->insert(
            'INSERT OR IGNORE INTO readings
               (device_id, ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on)
             VALUES (?, ?, ?,
                     (SELECT machine_id FROM machine_devices
                      WHERE device_id = ? AND from_ms <= ? AND (to_ms IS NULL OR to_ms > ?)
                      ORDER BY from_ms DESC LIMIT 1),
                     ?, ?, ?, ?)',
            [$deviceId, $r->tsMs, $shopId, $deviceId, $r->tsMs, $r->tsMs, $r->powerW, $r->voltageV, $r->currentA, (int) $r->relayOn],
        );
    }
}
