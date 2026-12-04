<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Clock\Clock;
use App\Http\Controllers\Api\StatusController as ApiStatus;
use App\Http\LiveFeed;
use App\Recorder\LiveSnapshot;
use App\Store\Device;
use App\Store\Devices;
use App\Store\Machines;
use Illuminate\Database\ConnectionInterface;
use Inertia\Inertia;
use Inertia\Response;

/**
 * The status page (contracts/ui-pages.md; 005 AS2-1 to AS2-5): every active machine with its plug,
 * then the plugs on no machine. The values are where the page starts; `useLiveShop` moves them on.
 */
final class StatusController extends WebController
{
    public function __invoke(string $shop, Clock $clock, LiveSnapshot $snapshot): Response
    {
        $shop = $this->shop($shop);
        $db = $this->store->reader();
        $now = $clock->wallMs();
        $live = LiveFeed::byDevice($snapshot->read($shop->id));
        $devices = [];
        $unassigned = [];
        foreach (Devices::list($db, $shop->id) as $d) {
            $devices[$d->id] = self::row($db, $d, $live[$d->id] ?? null, $now);
            if ($d->machineId === null) {
                $unassigned[] = $devices[$d->id];
            }
        }

        $machines = [];
        foreach (Machines::list($db, $shop->id) as $m) {
            if ($m->active) {
                $machines[] = [
                    'id' => $m->id, 'name' => $m->name, 'kind' => $m->kind,
                    'device' => $m->deviceId === null ? null : ($devices[$m->deviceId] ?? null),
                ];
            }
        }

        return Inertia::render('Status', [
            'machines' => $machines,
            'unassigned' => $unassigned,
            'server_now_ms' => $now,
            'threshold_ms' => $shop->gapThresholdS * 1000,
        ]);
    }

    /** @param array<string, mixed>|null $live */
    private static function row(ConnectionInterface $db, Device $d, ?array $live, int $now): array
    {
        return ['id' => $d->id, 'mac' => $d->mac, 'model' => $d->model, 'enabled' => $d->enabled]
            + ApiStatus::deviceStatus($db, $d, $live, $now);
    }
}
