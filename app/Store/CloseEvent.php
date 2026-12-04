<?php

declare(strict_types=1);

namespace App\Store;

/** `store::events::CloseEvent`. `cause` is a refined cause, if any (research.md R2/R6). */
final readonly class CloseEvent
{
    public function __construct(
        public int $id,
        public int $endedMs,
        public ?string $cause = null,
        public ?string $detail = null,
    ) {}
}
