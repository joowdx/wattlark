<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Actions\AddMachine;
use App\Actions\AssignPlug;
use App\Actions\Refusal;
use App\Actions\UpdateMachine;
use App\Http\Present;
use App\Http\WebError;
use App\Store\Device;
use App\Store\Devices;
use App\Store\Machine;
use App\Store\Machines;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;
use Symfony\Component\HttpFoundation\Response as HttpResponse;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

/**
 * Machines of a shop (005 AS3-1 to AS3-3): add, rename, take out of use, and put a plug on one.
 * A refusal of one machine's row names it in `errors._machine`, so the page shows it there.
 */
final class MachinesController extends WebController
{
    private const array OLD = ['name', 'kind', 'active', 'device_id'];

    public function index(Request $request, string $shop): Response
    {
        $db = $this->store->reader();
        $id = $this->shop($shop)->id;

        return Inertia::render('Machines', [
            'machines' => Present::all(Present::machine(...), Machines::list($db, $id)),
            'devices' => array_map(fn (Device $d): array => [
                'id' => $d->id, 'mac' => $d->mac, 'model' => $d->model,
                'enabled' => $d->enabled, 'machine_id' => $d->machineId,
            ], Devices::list($db, $id)),
            'kinds' => Machines::KINDS,
            'old' => array_intersect_key((array) $request->old(), array_flip(self::OLD)),
        ]);
    }

    public function store(Request $request, string $shop, AddMachine $add): HttpResponse
    {
        $id = $this->shop($shop)->id;
        $m = $add->handle(self::owner($request), $id, (string) $request->input('name', ''), (string) $request->input('kind', ''));

        return redirect(self::list($m), 303)->with('success', "{$m->name} added.");
    }

    /** Rename, or take out of use (`active=0`) and back. */
    public function update(Request $request, string $id, UpdateMachine $update): HttpResponse
    {
        $m = $this->machine($id);
        $name = $request->has('name') ? (string) $request->input('name') : null;
        $active = match ((string) $request->input('active', '')) {
            '1' => true,
            '0' => false,
            default => null,
        };
        try {
            $m = $update->handle(self::owner($request), $m->id, $name, $active);
        } catch (Refusal $e) {
            return WebError::back($e, $request, ['_machine' => (string) $m->id]);
        }

        return redirect(self::list($m), 303)->with('success', 'Machine saved.');
    }

    /** `POST /machines/{id}`: the 005 form's target, kept for an open old tab. */
    public function updateAlias(Request $request, string $id, UpdateMachine $update): HttpResponse
    {
        return $this->update($request, $id, $update);
    }

    /**
     * Put a plug on the machine, take it off (no `device_id`), or with `move=1` move it from the
     * machine holding it: two audited steps, the first undone if the second is refused (Rust
     * `ui::pages::machines::set_plug`).
     */
    public function plug(Request $request, string $id, AssignPlug $assign): HttpResponse
    {
        $m = $this->machine($id);
        $owner = self::owner($request);
        $row = ['_machine' => (string) $m->id];
        $device = self::optId($request, 'device_id');
        if ($device === -1) {
            return WebError::back(Refusal::invalid('device_id', 'device_id must be a whole number'), $request, $row);
        }
        $holder = null;
        foreach ($device === null ? [] : Machines::list($this->store->reader(), $m->shopId) as $other) {
            if ($other->deviceId === $device && $other->id !== $m->id) {
                $holder = $other;
            }
        }

        $moved = false;
        if ($holder !== null && $request->input('move') === '1') {
            try {
                $assign->handle($owner, $holder->id, null);
            } catch (Refusal $e) {
                return WebError::back($e, $request, $row);
            }
            $moved = true;
        }
        try {
            $assign->handle($owner, $m->id, $device);
        } catch (Refusal $e) {
            $alert = $holder !== null && $e->error === 'device_assigned_elsewhere'
                ? "This plug is on {$holder->name}. Take it off there first, or choose it again and confirm the move."
                : ($e->field === 'device_id' ? $e->getMessage() : null);
            if ($moved) {
                try {
                    $assign->handle($owner, $holder->id, $device);
                } catch (Refusal $back) {
                    logger()->error('plug move rollback failed', ['machine' => $holder->id, 'device' => $device, 'error' => $back->getMessage()]);
                    $alert = trim(($alert ?? '')." Putting the plug back on {$holder->name} failed too: it is now on no machine.");
                }
            }

            return WebError::back($e, $request, $row + ($alert === null ? [] : ['device_id' => $alert]));
        }

        return redirect(self::list($m), 303)->with('success', $device === null ? 'Plug taken off.' : 'Plug assigned.');
    }

    /** `POST /machines/{id}/plug`: the 005 form's target, kept for an open old tab. */
    public function plugAlias(Request $request, string $id, AssignPlug $assign): HttpResponse
    {
        return $this->plug($request, $id, $assign);
    }

    private function machine(string $raw): Machine
    {
        return Machines::get($this->store->reader(), self::id($raw)) ?? throw new NotFoundHttpException;
    }

    private static function list(Machine $m): string
    {
        return route('machines', ['shop' => $m->shopId], false)."#machine-{$m->id}";
    }
}
