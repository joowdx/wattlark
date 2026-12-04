<?php

declare(strict_types=1);

namespace App\Store;

use Illuminate\Database\ConnectionInterface;

/** Witness events (`store/events.rs`, data-model.md events): gaps and other things the server saw. */
final class Events
{
    public static function insert(ConnectionInterface $db, NewEvent $e): int
    {
        return Store::insertId(
            $db,
            'INSERT INTO events (shop_id, device_id, machine_id, kind, cause, started_ms, ended_ms,
                                 detail, actor_user_id)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)',
            [$e->shopId, $e->deviceId, $e->machineId, $e->kind, $e->cause, $e->startedMs, $e->endedMs, $e->detail, $e->actorUserId],
        );
    }

    public static function close(ConnectionInterface $db, CloseEvent $c): void
    {
        $db->update(
            'UPDATE events SET ended_ms = ?, cause = coalesce(?, cause), detail = coalesce(?, detail)
             WHERE id = ? AND ended_ms IS NULL',
            [$c->endedMs, $c->cause, $c->detail, $c->id],
        );
    }

    /**
     * A shop's events, newest first by `(started_ms, id)`, those after `$beforeId` in that order
     * left out (Rust `api::events::list`). `$fromMs` keeps events still running at or after it;
     * `$toMs` keeps those that started before it.
     *
     * @return list<EventRow>
     */
    public static function list(
        ConnectionInterface $db,
        int $shop,
        ?int $machine = null,
        ?int $device = null,
        ?string $kind = null,
        ?string $cause = null,
        ?int $fromMs = null,
        ?int $toMs = null,
        ?int $beforeId = null,
        int $limit = 100,
    ): array {
        $sql = 'SELECT * FROM events WHERE shop_id = ?';
        $bind = [$shop];
        foreach (['machine_id' => $machine, 'device_id' => $device, 'kind' => $kind, 'cause' => $cause] as $col => $v) {
            if ($v !== null) {
                $sql .= " AND {$col} = ?";
                $bind[] = $v;
            }
        }
        if ($fromMs !== null) {
            $sql .= ' AND (ended_ms IS NULL OR ended_ms >= ?)';
            $bind[] = $fromMs;
        }
        if ($toMs !== null) {
            $sql .= ' AND started_ms < ?';
            $bind[] = $toMs;
        }
        if ($beforeId !== null) {
            $sql .= ' AND (started_ms, id) < (SELECT started_ms, id FROM events WHERE id = ?)';
            $bind[] = $beforeId;
        }
        $sql .= ' ORDER BY started_ms DESC, id DESC LIMIT ?';
        $bind[] = $limit;

        return array_map(EventRow::fromRow(...), $db->select($sql, $bind));
    }

    /**
     * Every open event, oldest first.
     *
     * @return list<EventRow>
     */
    public static function listOpen(ConnectionInterface $db): array
    {
        return array_map(EventRow::fromRow(...), $db->select('SELECT * FROM events WHERE ended_ms IS NULL ORDER BY id'));
    }

    /**
     * Closes every open event at `$at` (or at its start, if later), noting why in the detail.
     * Used at startup for events a stopped server left open. Returns the device ids that had an
     * open gap.
     *
     * @return list<int>
     */
    public static function closeAllOpen(ConnectionInterface $db, int $at, string $note): array
    {
        $devices = $db->select("SELECT DISTINCT device_id FROM events WHERE ended_ms IS NULL AND kind = 'gap'", [], false);
        $db->update(
            "UPDATE events SET ended_ms = max(started_ms, ?),
                    detail = CASE detail WHEN '' THEN ? ELSE detail || '; ' || ? END
             WHERE ended_ms IS NULL",
            [$at, $note, $note],
        );

        return array_values(array_map(
            static fn (object $r): int => (int) $r->device_id,
            array_filter($devices, static fn (object $r): bool => $r->device_id !== null),
        ));
    }

    /**
     * Closes every open event of a device at `$at` (never before its start), noting why.
     * Returns how many were closed.
     */
    public static function closeOpenForDevice(ConnectionInterface $db, int $deviceId, int $at, string $note): int
    {
        return $db->update(
            "UPDATE events SET ended_ms = max(started_ms, ?),
                 detail = CASE WHEN detail = '' THEN ? ELSE detail || '; ' || ? END
             WHERE device_id = ? AND ended_ms IS NULL",
            [$at, $note, $note, $deviceId],
        );
    }
}
