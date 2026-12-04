<?php

declare(strict_types=1);

namespace App\Drivers;

/** One meter sample (Rust `Meter`). */
final readonly class Reading
{
    public function __construct(
        public float $powerW,
        public ?float $voltageV,
        public ?float $currentA,
    ) {}
}
