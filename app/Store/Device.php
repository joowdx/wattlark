<?php

declare(strict_types=1);

namespace App\Store;

/** `store::devices::Device`; `machineId` is the open assignment, if any. */
final readonly class Device
{
    public function __construct(
        public int $id,
        public int $shopId,
        public string $mac,
        public string $driver,
        public ?string $model,
        public int $accountId,
        public ?string $lastIp,
        public bool $enabled,
        public ?int $machineId,
    ) {}

    public static function fromRow(object $r): self
    {
        return new self(
            (int) $r->id,
            (int) $r->shop_id,
            (string) $r->mac,
            (string) $r->driver,
            $r->model === null ? null : (string) $r->model,
            (int) $r->account_id,
            $r->last_ip === null ? null : (string) $r->last_ip,
            (bool) $r->enabled,
            $r->machine_id === null ? null : (int) $r->machine_id,
        );
    }
}
