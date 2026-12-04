<?php

declare(strict_types=1);

namespace App\Actions;

/** Free bytes on the data directory's filesystem; null when it cannot be read (Rust `FreeSpace`). */
interface FreeSpace
{
    public function freeBytes(): ?int;
}
