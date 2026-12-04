<?php

declare(strict_types=1);

namespace App\Actions\Concerns;

use App\Actions\Refusal;
use App\Clock\Clock;
use App\Domain\EventKind;
use App\Store\Audit;
use App\Store\AuditWrite;
use App\Store\Device;
use App\Store\Devices;
use App\Store\Events;
use App\Store\NewEvent;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use LogicException;

/**
 * Rust `api::devices::set_enabled` / `write_enabled`. Asking for the state a device is already
 * in changes nothing. Disabling closes the device's open events; both write an instant event and
 * an audit entry. The recorder stops or starts polling when it sees `devices.enabled` change
 * (Rust stops the poller and flushes the writer first).
 */
trait SwitchesDevice
{
    public function __construct(private readonly Store $store, private readonly Clock $clock) {}

    private function switch(int $actor, int $id, bool $enabled): Device
    {
        $current = Devices::get($this->store->reader(), $id) ?? throw Refusal::notFound();
        if ($current->enabled === $enabled) {
            return $current;
        }
        $now = $this->clock->wallMs();

        return $this->store->transaction(function (ConnectionInterface $db) use ($actor, $id, $enabled, $now): Device {
            $d = Devices::get($db, $id) ?? throw Refusal::notFound();
            Devices::setEnabled($db, $id, $enabled);
            if ($enabled) {
                [$kind, $action, $detail] = [EventKind::DeviceEnabled, 'enable', 'enabled by the owner'];
            } else {
                $closed = Events::closeOpenForDevice($db, $id, $now, 'device disabled');
                $detail = $closed > 0 ? 'disabled by the owner; open events closed' : 'disabled by the owner';
                [$kind, $action] = [EventKind::DeviceDisabled, 'disable'];
            }
            Events::insert($db, NewEvent::device($d->shopId, $id, $d->machineId, $kind, null, $now)
                ->with(endedMs: $now, detail: $detail, actorUserId: $actor));
            Audit::append($db, $now, new AuditWrite($actor, $d->shopId, 'device', $id, $action, ['enabled' => $enabled]));

            return Devices::get($db, $id) ?? throw new LogicException('exists');
        });
    }
}
