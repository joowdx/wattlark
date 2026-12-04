<?php

declare(strict_types=1);

namespace App\Domain;

use InvalidArgumentException;

/** One good poll. */
final readonly class Sample
{
    /** @param int|null $onTimeS seconds the relay has been on (Rust `Option<u64>`, so ≥ 0) */
    public function __construct(
        public int $monoMs,
        public int $wallMs,
        public bool $relayOn,
        public ?int $onTimeS,
    ) {
        if ($onTimeS !== null && $onTimeS < 0) {
            throw new InvalidArgumentException("on-time must be ≥ 0, got {$onTimeS}");
        }
    }
}
