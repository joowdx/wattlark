<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Clock\Clock;
use App\Domain\EventKind;
use App\Domain\GapCause;
use App\Store\Events;
use App\Store\NewEvent;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;

/**
 * Startup recovery (Rust `clock::recover`, FR-007): closes what the previous run left open at
 * its last heartbeat, records a `server_stopped` gap per enabled device when the server was down
 * long enough, and starts a new `server_runs` row. Returns the run id.
 */
final class Recovery
{
    public static function recover(Store $store, Clock $clock, string $version): int
    {
        $now = $clock->wallMs();

        return $store->transaction(function (ConnectionInterface $db) use ($now, $version): int {
            $prev = $db->selectOne('SELECT heartbeat_ms FROM server_runs ORDER BY id DESC LIMIT 1');
            if ($prev !== null) {
                $beat = (int) $prev->heartbeat_ms;
                $hadGap = Events::closeAllOpen($db, $beat, 'closed when the server stopped');
                if ($now - $beat >= Heartbeat::STOPPED_MIN_MS) {
                    self::stoppedGaps($db, $beat, $now, $hadGap);
                }
            }

            return (int) $db->selectOne(
                'INSERT INTO server_runs (started_ms, heartbeat_ms, version) VALUES (?, ?, ?) RETURNING id',
                [$now, $now, $version],
                false,
            )->id;
        });
    }

    /** @param  list<int>  $hadGap */
    private static function stoppedGaps(ConnectionInterface $db, int $beat, int $now, array $hadGap): void
    {
        $rows = $db->select(
            'SELECT d.id, d.shop_id, md.machine_id,
                    (SELECT max(ts_ms) FROM readings r WHERE r.device_id = d.id) AS last
             FROM devices d
             LEFT JOIN machine_devices md ON md.device_id = d.id AND md.to_ms IS NULL
             WHERE d.enabled = 1 ORDER BY d.id',
            [],
            false,
        );
        $detail = 'server was not running for '.intdiv(max($now - $beat, 0), 1000).' s';
        foreach ($rows as $r) {
            $device = (int) $r->id;
            $started = in_array($device, $hadGap, true) ? $beat : ($r->last === null ? $beat : (int) $r->last);
            $e = NewEvent::device(
                (int) $r->shop_id,
                $device,
                $r->machine_id === null ? null : (int) $r->machine_id,
                EventKind::Gap,
                GapCause::ServerStopped,
                min($started, $now),
            )->with(endedMs: $now, detail: $detail);
            Events::insert($db, $e);
        }
    }
}
