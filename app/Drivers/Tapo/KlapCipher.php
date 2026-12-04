<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

/**
 * KLAP v2 session cipher, ported from tapo 0.13.0 (klap_cipher.rs and the hashes of
 * klap_protocol.rs). Byte-compatible with tests/Fixtures/klap_vectors.json.
 */
final class KlapCipher
{
    public readonly string $key;

    public readonly string $iv;

    public readonly string $sig;

    /** i32, as the crate keeps it; wraps on overflow. */
    private int $seq;

    public function __construct(string $localSeed, string $remoteSeed, string $authHash)
    {
        $localHash = $localSeed.$remoteSeed.$authHash;
        $ivHash = hash('sha256', 'iv'.$localHash, true);
        $this->key = substr(hash('sha256', 'lsk'.$localHash, true), 0, 16);
        $this->iv = substr($ivHash, 0, 12);
        $this->seq = self::i32(unpack('N', substr($ivHash, 28, 4))[1]);
        $this->sig = substr(hash('sha256', 'ldk'.$localHash, true), 0, 28);
    }

    public static function authHash(string $login, #[\SensitiveParameter] string $password): string
    {
        return hash('sha256', sha1($login, true).sha1($password, true), true);
    }

    /** What the device answers after its remote seed in handshake1. */
    public static function handshake1Hash(string $localSeed, string $remoteSeed, string $authHash): string
    {
        return hash('sha256', $localSeed.$remoteSeed.$authHash, true);
    }

    public static function handshake2Payload(string $localSeed, string $remoteSeed, string $authHash): string
    {
        return hash('sha256', $remoteSeed.$localSeed.$authHash, true);
    }

    public static function wrappingIncrement(int $seq): int
    {
        return self::i32($seq + 1);
    }

    public function seq(): int
    {
        return $this->seq;
    }

    /**
     * Advances seq and encrypts, as the crate's encrypt() does.
     *
     * @return array{0: string, 1: int} the request body and its seq
     */
    public function encrypt(string $plain): array
    {
        $this->seq = self::wrappingIncrement($this->seq);

        return [$this->encryptAt($this->seq, $plain), $this->seq];
    }

    /** sha256(sig . BE(seq) . cipher) . cipher, with AES-128-CBC/PKCS#7 under iv . BE(seq). */
    public function encryptAt(int $seq, string $plain): string
    {
        $cipher = openssl_encrypt($plain, 'aes-128-cbc', $this->key, OPENSSL_RAW_DATA, $this->ivSeq($seq));

        return hash('sha256', $this->sig.pack('N', $seq & 0xFFFFFFFF).$cipher, true).$cipher;
    }

    /** The crate skips the signature without checking it. */
    public function decrypt(int $seq, string $body): string
    {
        if (strlen($body) < 32) {
            throw TapoError::other(sprintf('Response of %d bytes is shorter than its 32-byte signature', strlen($body)));
        }
        $plain = openssl_decrypt(substr($body, 32), 'aes-128-cbc', $this->key, OPENSSL_RAW_DATA, $this->ivSeq($seq));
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

    public function ivSeq(int $seq): string
    {
        return $this->iv.pack('N', $seq & 0xFFFFFFFF);
    }

    private static function i32(int $n): int
    {
        $n &= 0xFFFFFFFF;

        return $n >= 0x80000000 ? $n - 0x100000000 : $n;
    }
}
