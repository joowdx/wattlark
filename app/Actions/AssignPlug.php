<?php

declare(strict_types=1);

namespace App\Actions;

use App\Clock\Clock;
use App\Store\Audit;
use App\Store\AuditWrite;
use App\Store\Devices;
use App\Store\Machine;
use App\Store\Machines;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use stdClass;

/**
 * Rust `api::machines::set_device`: puts a plug on a machine (closing the machine's previous
 * assignment) or, with no device, takes the machine's plug off. The recorder picks the change up
 * from `machine_devices`.
 */
final readonly class AssignPlug
{
    public function __construct(private Store $store, private Clock $clock) {}

    public function handle(int $actor, int $machineId, ?int $deviceId): Machine
    {
        $now = $this->clock->wallMs();

        return $this->store->transaction(function (ConnectionInterface $db) use ($actor, $machineId, $deviceId, $now): Machine {
            $m = Machines::get($db, $machineId) ?? throw Refusal::notFound();
            $deviceId === null
                ? $this->unassign($db, $actor, $m, $now)
                : $this->assign($db, $actor, $m, $deviceId, $now);

            return Machines::get($db, $machineId) ?? throw Refusal::notFound();
        });
    }

    private function assign(ConnectionInterface $db, int $actor, Machine $m, int $deviceId, int $now): void
    {
        $d = Devices::get($db, $deviceId) ?? throw Refusal::invalid('device_id', 'no such device');
        if ($d->shopId !== $m->shopId) {
            throw Refusal::invalid('device_id', 'the device belongs to another shop');
        }
        $current = Machines::openForDevice($db, $deviceId);
        if ($current !== null) {
            if ($current[1] === $m->id) {
                return;
            }
            throw Refusal::conflict('device_assigned_elsewhere', 'the device is assigned to another machine; unassign it first');
        }
        $data = new stdClass;
        $old = Machines::openForMachine($db, $m->id);
        if ($old !== null) {
            Machines::close($db, $old[0], $now);
            $data->replaced_device_id = $old[1];
        }
        $row = Machines::open($db, $m->shopId, $m->id, $deviceId, $now);
        $data->machine_id = $m->id;
        $data->device_id = $deviceId;
        Audit::append($db, $now, new AuditWrite($actor, $m->shopId, 'assignment', $row, 'assign', $data));
    }

    private function unassign(ConnectionInterface $db, int $actor, Machine $m, int $now): void
    {
        $open = Machines::openForMachine($db, $m->id);
        if ($open === null) {
            return;
        }
        [$row, $device] = $open;
        Machines::close($db, $row, $now);
        Audit::append($db, $now, new AuditWrite($actor, $m->shopId, 'assignment', $row, 'unassign',
            ['machine_id' => $m->id, 'device_id' => $device]));
    }
}
