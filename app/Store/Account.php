<?php

declare(strict_types=1);

namespace App\Store;

/** `store::accounts::Account`. The ciphertext is never selected into it. */
final readonly class Account
{
    public function __construct(
        public int $id,
        public int $shopId,
        public string $vendor,
        public string $login,
        public string $status,
        public int $passwordSetMs,
    ) {}

    public static function fromRow(object $r): self
    {
        return new self((int) $r->id, (int) $r->shop_id, (string) $r->vendor, (string) $r->login, (string) $r->status, (int) $r->password_set_ms);
    }
}
