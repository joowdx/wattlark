<?php

declare(strict_types=1);

namespace App\Store;

/**
 * One change to record (`store::audit::AuditWrite`). `data` holds the new values; passwords must
 * already be `"<set>"`. Pass `new \stdClass` (or an `(object)` cast) for objects: a PHP `[]`
 * encodes as a JSON array.
 */
final readonly class AuditWrite
{
    /** @param int|null $actor null for changes the server makes itself */
    public function __construct(
        public ?int $actor,
        public ?int $shop,
        public string $entity,
        public int $entityId,
        public string $action,
        public mixed $data,
    ) {}
}
