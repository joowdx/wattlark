<?php

declare(strict_types=1);

namespace App\Drivers;

/** What the device says about itself (MAC check, relay, restart detection). */
final readonly class DeviceInfo
{
    public function __construct(
        /** Canonical form AA:BB:CC:DD:EE:FF. */
        public string $mac,
        public string $model,
        public bool $relayOn,
        /** Seconds the relay has been on (research.md R2), if the device reports it. */
        public ?int $onTimeS,
    ) {}
}
