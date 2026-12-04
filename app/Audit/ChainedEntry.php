<?php

declare(strict_types=1);

namespace App\Audit;

/** A stored entry with its chain fields; both hashes are 32 raw bytes. */
final readonly class ChainedEntry
{
    public function __construct(
        public Entry $entry,
        public string $prevHash,
        public string $hash,
    ) {}

    public function withEntry(Entry $entry): self
    {
        return new self($entry, $this->prevHash, $this->hash);
    }
}
