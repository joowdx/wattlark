<?php

declare(strict_types=1);

namespace App\Store;

/** `store::machines::Machine`; `deviceId` is the open assignment, if any. */
final readonly class Machine
{
    public function __construct(
        public int $id,
        public int $shopId,
        public string $name,
        public string $kind,
        public bool $active,
        public ?int $deviceId,
    ) {}

    public static function fromRow(object $r): self
    {
        return new self(
            (int) $r->id,
            (int) $r->shop_id,
            (string) $r->name,
            (string) $r->kind,
            (bool) $r->active,
            $r->device_id === null ? null : (int) $r->device_id,
        );
    }
}
