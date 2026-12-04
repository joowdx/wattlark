<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Actions\DisableDevice;
use App\Actions\EnableDevice;
use App\Actions\RegisterPlug;
use App\Actions\Scan;
use App\Clock\Clock;
use App\Drivers\DriverSpec;
use App\Drivers\Registry;
use App\Http\Controllers\Api\StatusController;
use App\Http\LiveFeed;
use App\Http\Present;
use App\Recorder\LiveSnapshot;
use App\Store\Accounts;
use App\Store\Devices;
use App\Domain\Mac;
use App\Store\Machines;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Cache;
use Inertia\Inertia;
use Inertia\Response;

/** Plugs and the scan results (contracts/ui-pages.md; 005 AS1-6 to AS1-9). */
final class PlugsController extends WebController
{
    /** The form fields a refused scan or register brings back to the page. */
    private const array OLD = ['account_id', 'target', 'mac', 'ip', 'driver', 'machine_id'];

    public function index(Request $request, string $shop, Registry $registry, Clock $clock, LiveSnapshot $snapshot): Response
    {
        $shop = $this->shop($shop)->id;
        $db = $this->store->reader();
        $now = $clock->wallMs();
        $live = LiveFeed::byDevice($snapshot->read($shop));
        $devices = [];
        foreach (Devices::list($db, $shop) as $d) {
            $st = StatusController::deviceStatus($db, $d, $live[$d->id] ?? null, $now);
            $devices[] = [
                'id' => $d->id, 'mac' => $d->mac, 'ip' => $st['ip'], 'driver' => $d->driver, 'model' => $d->model,
                'account_id' => $d->accountId, 'machine_id' => $d->machineId, 'enabled' => $d->enabled, 'state' => $st['state'],
            ];
        }

        return Inertia::render('Plugs', [
            'devices' => $devices,
            'drivers' => array_map(static fn (DriverSpec $s): string => $s->id, $registry->drivers()),
            'old' => array_filter(
                array_intersect_key((array) $request->old(), array_flip(self::OLD)),
                static fn (mixed $v): bool => is_string($v),
            ),
        ] + $this->choices($shop));
    }

    public function scan(Request $request, string $shop, Scan $scan, Clock $clock): RedirectResponse
    {
        $shop = $this->shop($shop)->id;
        $target = trim((string) $request->input('target', ''));
        $account = self::optId($request, 'account_id') ?? -1;
        $found = $scan->handle($shop, $account, null, $target === '' ? null : $target);
        Cache::forever(self::resultKey($shop), [
            'at_ms' => $clock->wallMs(),
            'account_id' => $account,
            'target' => $target === '' ? null : $target,
            'found' => array_map(static fn (array $f): array => [
                'mac' => $f['mac'], 'ip' => $f['ip'], 'model' => $f['model'], 'driver' => $f['driver'],
            ], $found),
        ]);

        return to_route('plugs.scan', ['shop' => $shop], 303);
    }

    public function results(string $shop): Response|RedirectResponse
    {
        $shop = $this->shop($shop)->id;
        $result = Cache::get(self::resultKey($shop));
        if (! is_array($result)) {
            return to_route('plugs', ['shop' => $shop], 303);
        }
        $db = $this->store->reader();
        $names = [];
        foreach (Machines::list($db, $shop) as $m) {
            $names[$m->id] = $m->name;
        }
        // Registered or not as of now, not as of the scan.
        foreach ($result['found'] as &$f) {
            $d = Devices::byMac($db, Mac::parse($f['mac']));
            $f['registered_device_id'] = $d?->id;
            $f['machine_name'] = $d?->machineId === null ? null : ($names[$d->machineId] ?? null);
        }
        unset($f);

        return Inertia::render('Scan', ['result' => $result] + $this->choices($shop));
    }

    public function store(Request $request, string $shop, RegisterPlug $register): RedirectResponse
    {
        $shop = $this->shop($shop)->id;
        $ip = trim((string) $request->input('ip', ''));
        $device = $register->handle(
            self::owner($request),
            $shop,
            (string) $request->input('mac', ''),
            (string) $request->input('driver', ''),
            self::optId($request, 'account_id') ?? -1,
            $ip === '' ? null : $ip,
            self::optId($request, 'machine_id'),
        );

        return redirect("/shops/{$shop}/status#device-{$device->id}", 303); // to_route('status') with T084
    }

    public function enable(Request $request, string $id, EnableDevice $enable): RedirectResponse
    {
        $d = $this->device($id);
        $enable->handle(self::owner($request), $d->id);

        return to_route('plugs', ['shop' => $d->shopId], 303)->with('success', 'Plug enabled.');
    }

    public function disable(Request $request, string $id, DisableDevice $disable): RedirectResponse
    {
        $d = $this->device($id);
        $disable->handle(self::owner($request), $d->id);

        return to_route('plugs', ['shop' => $d->shopId], 303)->with('success', 'Plug disabled. It is no longer recorded.');
    }

    /** @return array{accounts: list<array<string, mixed>>, machines: list<array<string, mixed>>} */
    private function choices(int $shop): array
    {
        $db = $this->store->reader();

        return [
            'accounts' => Present::all(Present::account(...), Accounts::list($db, $shop)),
            'machines' => Present::all(Present::machine(...), Machines::list($db, $shop)),
        ];
    }

    private static function resultKey(int $shop): string
    {
        return 'scan_result:'.$shop;
    }
}
