<?php

declare(strict_types=1);

namespace App\Drivers;

/**
 * LAN scan for one vendor.
 *
 * The recorder runs discoverers inside AMPHP v3 fibers, so implementations may suspend the fiber
 * on I/O; the method looks synchronous.
 */
interface Discoverer
{
    /**
     * @param  string  $target  a broadcast address (ending in .255) or one unicast IP
     * @return list<DiscoveredPlug>
     *
     * @throws DriverError
     */
    public function discover(string $target, Credentials $credentials, int $timeoutMs): array;
}
