<?php

declare(strict_types=1);

namespace App\Store;

use App\Domain\EventKind;
use App\Domain\GapCause;

/** `store::events::NewEvent`. `endedMs` is `startedMs` for instant events. */
final readonly class NewEvent
{
    public function __construct(
        public int $shopId,
        public ?int $deviceId,
        public ?int $machineId,
        public string $kind,
        public ?string $cause,
        public int $startedMs,
        public ?int $endedMs = null,
        public string $detail = '',
        public ?int $actorUserId = null,
    ) {}

    /** An open event for one device with no detail yet. */
    public static function device(
        int $shop,
        int $device,
        ?int $machine,
        EventKind $kind,
        ?GapCause $cause,
        int $startedMs,
    ): self {
        return new self($shop, $device, $machine, $kind->value, $cause?->value, $startedMs);
    }

    /** A copy with the named fields replaced (Rust's struct-update syntax). */
    public function with(mixed ...$changes): self
    {
        return new self(...[...get_object_vars($this), ...$changes]);
    }
}
