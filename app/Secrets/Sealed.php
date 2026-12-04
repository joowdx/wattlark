<?php

declare(strict_types=1);

namespace App\Secrets;

/** An encrypted vendor password as stored in `vendor_accounts` (password_ct, password_nonce). */
final readonly class Sealed
{
    public function __construct(
        /** Ciphertext followed by the 16-byte Poly1305 tag. */
        public string $ciphertext,
        /** 24 random bytes. */
        public string $nonce,
    ) {}
}
