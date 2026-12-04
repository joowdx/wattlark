<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

/**
 * TPAP session cipher, ported from tapo 0.13.0 tpap_cipher.rs: AES-128-CCM with a 16-byte tag,
 * key and nonce from HKDF of the shared key. A body is BE(seq) . ciphertext . tag.
 * Byte-compatible with tests/Fixtures/tpap_vectors.json.
 */
final class TpapCipher
{
    private const int TAG_LENGTH = 16;

    public readonly string $key;

    public readonly string $baseNonce;

    /** i32, as the crate keeps it; the next request takes it, then it wraps on overflow. */
    private int $seq;

    public function __construct(#[\SensitiveParameter] string $sharedKey, int $startSeq)
    {
        $this->key = hash_hkdf('sha256', $sharedKey, 16, 'tp-kdf-info-aes128-key', 'tp-kdf-salt-aes128-key');
        $this->baseNonce = hash_hkdf('sha256', $sharedKey, 12, 'tp-kdf-info-aes128-iv', 'tp-kdf-salt-aes128-iv');
        $this->seq = $startSeq;
    }

    /**
     * Encrypts at the current seq and advances it (fetch_add).
     *
     * @return array{0: string, 1: int} the request body and its seq
     */
    public function encrypt(string $plain): array
    {
        $seq = $this->seq;
        $this->seq = KlapCipher::wrappingIncrement($seq);

        return [$this->encryptAt($seq, $plain), $seq];
    }

    public function encryptAt(int $seq, string $plain): string
    {
        $tag = '';
        $cipher = openssl_encrypt($plain, 'aes-128-ccm', $this->key, OPENSSL_RAW_DATA, $this->nonce($seq), $tag, '', self::TAG_LENGTH);
        if ($cipher === false) {
            throw TapoError::other('Encryption error: Error');
        }

        return pack('N', $seq & 0xFFFFFFFF).$cipher.$tag;
    }

    /** @throws TapoError (Other) with the crate's anyhow text */
    public function decrypt(int $seq, string $body): string
    {
        if (strlen($body) < 4 + self::TAG_LENGTH) {
            throw TapoError::other(sprintf('Response of %d bytes is shorter than its 4-byte sequence number and %d-byte tag', strlen($body), self::TAG_LENGTH));
        }
        $bodySeq = unpack('N', $body)[1];
        $bodySeq = $bodySeq >= 0x80000000 ? $bodySeq - 0x100000000 : $bodySeq;
        if ($bodySeq !== $seq) {
            throw TapoError::other("Response has the sequence number $bodySeq, but the request has $seq");
        }
        $cipher = substr($body, 4, -self::TAG_LENGTH);
        $plain = openssl_decrypt($cipher, 'aes-128-ccm', $this->key, OPENSSL_RAW_DATA, $this->nonce($seq), substr($body, -self::TAG_LENGTH));
        while (openssl_error_string() !== false) {
            // drain OpenSSL's queue so a later call does not see this failure
        }
        if ($plain === false) {
            throw TapoError::other('Decryption error: Error');
        }
        if (! mb_check_encoding($plain, 'UTF-8')) {
            throw TapoError::other('invalid utf-8 sequence in decrypted response');
        }

        return $plain;
    }

    public function nonce(int $seq): string
    {
        return substr($this->baseNonce, 0, 8).pack('N', $seq & 0xFFFFFFFF);
    }
}
