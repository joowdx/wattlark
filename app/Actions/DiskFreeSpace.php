<?php

declare(strict_types=1);

namespace App\Actions;

/** Free space of the filesystem holding the data directory (Rust `DiskFreeSpace`). */
final readonly class DiskFreeSpace implements FreeSpace
{
    public function __construct(private string $dir) {}

    public function freeBytes(): ?int
    {
        $free = @disk_free_space($this->dir);

        return $free === false ? null : (int) $free;
    }
}
