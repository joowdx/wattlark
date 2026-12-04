<?php

declare(strict_types=1);

namespace App\Store;

/** `store::events::EventRow`. */
final readonly class EventRow
{
    public function __construct(
        public int $id,
        public int $shopId,
        public ?int $deviceId,
        public ?int $machineId,
        public string $kind,
        public ?string $cause,
        public int $startedMs,
        public ?int $endedMs,
        public string $detail,
        public ?int $actorUserId,
    ) {}

    public static function fromRow(object $r): self
    {
        $int = static fn (mixed $v): ?int => $v === null ? null : (int) $v;

        return new self(
            (int) $r->id,
            (int) $r->shop_id,
            $int($r->device_id),
            $int($r->machine_id),
            (string) $r->kind,
            $r->cause === null ? null : (string) $r->cause,
            (int) $r->started_ms,
            $int($r->ended_ms),
            (string) $r->detail,
            $int($r->actor_user_id),
        );
    }
}
