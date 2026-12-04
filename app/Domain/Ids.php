<?php

declare(strict_types=1);

namespace App\Domain;

/**
 * Port of crates/wattlark-core/src/ids.rs (ShopId, MachineId, DeviceId, AccountId, UserId,
 * EventId).
 *
 * Deliberately empty: the PHP side uses plain `int` row ids. In Rust the newtypes were free and
 * stopped a device id being passed as a shop id; in PHP wrapper objects would have to be boxed
 * and unboxed at every Eloquent, query-builder and JSON boundary, and named parameters plus
 * descriptive names (`$deviceId`, `$shopId`) already carry the intent. Ids are 64-bit, which a
 * PHP int holds on every supported platform.
 */
final class Ids
{
    private function __construct() {}
}
