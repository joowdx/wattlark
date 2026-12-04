<?php

declare(strict_types=1);

namespace App\Drivers;

/**
 * One device, owned by exactly one poller. Implementations connect lazily and re-connect after an
 * error. There is deliberately no method that switches the relay (FR-032).
 *
 * The recorder runs drivers inside AMPHP v3 fibers, so implementations may suspend the fiber on
 * I/O; the methods look synchronous.
 */
interface PlugDriver
{
    /** @throws DriverError */
    public function info(): DeviceInfo;

    /** @throws DriverError */
    public function read(): Reading;
}
