<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\ShopRules;
use App\Clock\Clock;
use App\Http\ApiResponse;
use App\Http\LiveFeed;
use App\Recorder\LiveSnapshot;
use App\Store\Device;
use App\Store\Devices;
use App\Store\Machines;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Http\Response;

/**
 * Rust `api::status::status`. The recorder's state comes from its live snapshot file (R6); a
 * device that is not in it (not polled yet, or the recorder is down) shows what Rust shows for a
 * device missing from the live map: an open gap from the database, else recording since now.
 */
final class StatusController extends ApiController
{
    public function __invoke(string $shop, Store $store, Clock $clock, LiveSnapshot $snapshot): Response
    {
        $shop = self::id($shop);
        ShopRules::require($store, $shop);
        $now = $clock->wallMs();
        $db = $store->reader();
        $devices = [];
        foreach (Devices::list($db, $shop) as $d) {
            $devices[$d->id] = $d;
        }
        $live = LiveFeed::byDevice($snapshot->read($shop));

        $machines = [];
        foreach (Machines::list($db, $shop) as $m) {
            if (! $m->active) {
                continue;
            }
            $base = ['machine_id' => $m->id, 'machine_name' => $m->name, 'kind' => $m->kind, 'device_id' => $m->deviceId];
            $d = $m->deviceId === null ? null : ($devices[$m->deviceId] ?? null);
            $machines[] = $d === null
                ? $base + ['ip' => null, 'state' => 'unassigned', 'gap_cause' => null, 'since_ms' => self::unassignedSince($db, $m->id), 'last_reading' => null]
                : $base + self::deviceStatus($db, $d, $live[$d->id] ?? null, $now);
        }
        $unassigned = [];
        foreach ($devices as $d) {
            if ($d->machineId === null) {
                $unassigned[] = ['device_id' => $d->id, 'mac' => $d->mac] + self::deviceStatus($db, $d, $live[$d->id] ?? null, $now);
            }
        }

        return ApiResponse::sorted(['shop_id' => $shop, 'generated_ms' => $now, 'machines' => $machines, 'unassigned' => $unassigned]);
    }

    /** @param array<string, mixed>|null $l the device's snapshot entry */
    private static function deviceStatus(ConnectionInterface $db, Device $d, ?array $l, int $now): array
    {
        // A disabled device ignores the snapshot; so does an enabled one the recorder still
        // reports as disabled (it has not seen the change yet).
        if (! $d->enabled || ($l['state'] ?? null) === 'disabled') {
            $l = null;
        }
        $reading = $l === null || $l['reading'] === null ? null : LiveFeed::reading($l['reading']);
        if ($reading === null) {
            $r = $db->selectOne(
                'SELECT ts_ms, power_w, voltage_v, current_a, relay_on FROM readings
                 WHERE device_id = ? ORDER BY ts_ms DESC LIMIT 1',
                [$d->id],
            );
            $reading = $r === null ? null : ReadingsController::raw($r);
        }
        $ip = $l['ip'] ?? $d->lastIp;
        if (! $d->enabled) {
            $since = $db->scalar("SELECT max(started_ms) FROM events WHERE device_id = ? AND kind = 'device_disabled'", [$d->id]);
            [$state, $cause, $since] = ['disabled', null, $since === null ? $now : (int) $since];
        } elseif ($l !== null) {
            [$state, $cause, $since] = [(string) $l['state'], $l['gap_cause'], (int) $l['since_ms']];
        } else {
            $gap = $db->selectOne("SELECT cause, started_ms FROM events WHERE device_id = ? AND kind = 'gap' AND ended_ms IS NULL", [$d->id]);
            [$state, $cause, $since] = $gap === null ? ['recording', null, $now] : ['gap', $gap->cause, (int) $gap->started_ms];
        }

        return ['ip' => $ip, 'state' => $state, 'gap_cause' => $cause, 'since_ms' => $since, 'last_reading' => $reading];
    }

    private static function unassignedSince(ConnectionInterface $db, int $machine): int
    {
        $since = $db->scalar(
            "SELECT coalesce(
                 (SELECT max(to_ms) FROM machine_devices WHERE machine_id = ?),
                 (SELECT min(ts_ms) FROM audit_log WHERE entity = 'machine' AND entity_id = ?))",
            [$machine, $machine],
        );

        return $since === null ? 0 : (int) $since;
    }
}
