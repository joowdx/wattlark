<?php

declare(strict_types=1);

namespace App\Secrets;

use SodiumException;

/**
 * Vendor password encryption (compat.md section 3): XChaCha20-Poly1305 IETF with a random
 * 24-byte nonce per encryption and the account id as an 8-byte big-endian AAD, so a ciphertext
 * copied to another account row does not decrypt. The ciphertext includes the 16-byte tag.
 */
final readonly class Sealer
{
    public const int NONCE_LENGTH = SODIUM_CRYPTO_AEAD_XCHACHA20POLY1305_IETF_NPUBBYTES;

    public function __construct(private MasterKey $key) {}

    public function encrypt(int $accountId, Secret $password): Sealed
    {
        $nonce = random_bytes(self::NONCE_LENGTH);
        $ct = sodium_crypto_aead_xchacha20poly1305_ietf_encrypt(
            $password->expose(), self::aad($accountId), $nonce, $this->key->bytes(),
        );

        return new Sealed($ct, $nonce);
    }

    /** @throws DecryptError for a wrong key, account id, nonce or tampered ciphertext */
    public function decrypt(int $accountId, string $ciphertext, string $nonce): Secret
    {
        if (strlen($nonce) !== self::NONCE_LENGTH) {
            throw new DecryptError;
        }
        try {
            $plain = sodium_crypto_aead_xchacha20poly1305_ietf_decrypt(
                $ciphertext, self::aad($accountId), $nonce, $this->key->bytes(),
            );
        } catch (SodiumException) {
            throw new DecryptError;
        }
        if ($plain === false || ! mb_check_encoding($plain, 'UTF-8')) {
            throw new DecryptError;
        }

        return new Secret($plain);
    }

    /** `account_id.to_be_bytes()`: an i64 as 8 big-endian bytes. */
    private static function aad(int $accountId): string
    {
        return pack('J', $accountId);
    }
}
