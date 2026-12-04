<?php

declare(strict_types=1);

namespace App\Recorder;

use JsonSerializable;

/**
 * The storage estimate (Rust `retention::Storage`), serialised as `/health` shows it:
 * `{"bytes_per_day", "days_left", "free_bytes", "low"}` (keys sorted, as serde_json emits them).
 */
final readonly class Storage implements JsonSerializable
{
    public function __construct(
        public ?int $freeBytes,
        public int $bytesPerDay,
        public ?float $daysLeft,
        public bool $low,
    ) {}

    /** @return array{bytes_per_day: int, days_left: ?float, free_bytes: ?int, low: bool} */
    public function jsonSerialize(): array
    {
        return [
            'bytes_per_day' => $this->bytesPerDay,
            'days_left' => $this->daysLeft,
            'free_bytes' => $this->freeBytes,
            'low' => $this->low,
        ];
    }
}
