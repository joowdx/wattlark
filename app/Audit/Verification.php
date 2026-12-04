<?php

declare(strict_types=1);

namespace App\Audit;

/** `wattlark_core::audit::Verify`: Ok { entries } or Broken { first_bad_seq }. */
final readonly class Verification
{
    private function __construct(
        public bool $ok,
        public ?int $entries,
        public ?int $firstBadSeq,
    ) {}

    public static function ok(int $entries): self
    {
        return new self(true, $entries, null);
    }

    public static function broken(int $firstBadSeq): self
    {
        return new self(false, null, $firstBadSeq);
    }
}
