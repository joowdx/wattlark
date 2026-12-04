<?php

declare(strict_types=1);

namespace App\Store;

/** A stored audit row as the API returns it (`store::audit::AuditRow`). */
final readonly class AuditRow
{
    /** @param mixed $data decoded with `Chain::parseData` (stdClass for objects) */
    public function __construct(
        public int $seq,
        public int $tsMs,
        public ?int $actorUserId,
        public ?int $shopId,
        public string $entity,
        public int $entityId,
        public string $action,
        public mixed $data,
    ) {}
}
