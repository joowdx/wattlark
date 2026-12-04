<?php

declare(strict_types=1);

namespace App\Audit;

/** One audit record before chaining (`wattlark_core::audit::AuditEntry`). */
final readonly class Entry
{
    /** @param mixed $data decoded JSON value (stdClass for objects, see CanonicalJson) */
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

    /** A copy with the named fields replaced; `null` for actor or shop must be passed explicitly. */
    public function with(mixed ...$changes): self
    {
        return new self(...[...get_object_vars($this), ...$changes]);
    }
}
