<?php

declare(strict_types=1);

namespace App\Drivers;

/** A device seen by a LAN scan (Rust `Found`). */
final readonly class DiscoveredPlug
{
    public function __construct(
        /** Canonical form AA:BB:CC:DD:EE:FF. */
        public string $mac,
        public string $ip,
        public string $model,
    ) {}
}
