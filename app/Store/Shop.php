<?php

declare(strict_types=1);

namespace App\Store;

/** `store::shops::Shop`. */
final readonly class Shop
{
    public function __construct(
        public int $id,
        public string $name,
        public string $timeZone,
        public int $gapThresholdS,
    ) {}

    public static function fromRow(object $r): self
    {
        return new self((int) $r->id, (string) $r->name, (string) $r->time_zone, (int) $r->gap_threshold_s);
    }
}
