<?php

declare(strict_types=1);

namespace App\Recorder\Fake;

use App\Actions\FreeSpace;

/** Free disk space the recorder sees (Rust tests/common `FakeFree`); null makes reading it fail. */
final class FakeFreeSpace implements FreeSpace
{
    public function __construct(public ?int $bytes = 1_000_000_000_000) {}

    public function freeBytes(): ?int
    {
        return $this->bytes;
    }
}
