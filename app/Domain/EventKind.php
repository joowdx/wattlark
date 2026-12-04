<?php

declare(strict_types=1);

namespace App\Domain;

/** `events.kind`. `cases()` is Rust's `ALL`, `tryFrom()` its `parse`, `->value` its `as_str`. */
enum EventKind: string
{
    case Gap = 'gap';
    case RelayOff = 'relay_off';
    case PlugRestarted = 'plug_restarted';
    case AddressChanged = 'address_changed';
    case WrongDevice = 'wrong_device';
    case DeviceDisabled = 'device_disabled';
    case DeviceEnabled = 'device_enabled';
    case ClockAdjusted = 'clock_adjusted';
    case StorageLow = 'storage_low';
}
