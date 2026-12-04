<?php

declare(strict_types=1);

namespace App\Secrets;

use InvalidArgumentException;
use LogicException;
use SensitiveParameter;

/**
 * The 32-byte master key in the file named by WATTLARK_KEY (port of
 * `wattlark_server::secrets::MasterKey`, compat.md section 3). The bytes are held in a Secret,
 * so dumps never show them.
 */
final class MasterKey
{
    public const int LENGTH = SODIUM_CRYPTO_AEAD_XCHACHA20POLY1305_IETF_KEYBYTES;

    private function __construct(private readonly Secret $key) {}

    public static function fromBytes(#[SensitiveParameter] string $bytes): self
    {
        if (strlen($bytes) !== self::LENGTH) {
            throw new InvalidArgumentException('a master key is exactly 32 bytes');
        }

        return new self(new Secret($bytes));
    }

    /**
     * Loads the key, creating it (mode 0600, fsynced) on first start. Refuses group/other
     * permissions and any length but 32 bytes.
     *
     * @return array{0: self, 1: bool} the key and whether it was just created
     *
     * @throws KeyError
     */
    public static function loadOrCreate(string $path): array
    {
        clearstatcache(true, $path);
        if (! file_exists($path) && ! is_link($path)) {
            return [self::create($path), true];
        }
        $stat = @stat($path);
        if ($stat === false) {
            throw KeyError::io($path, error_get_last()['message'] ?? 'cannot stat');
        }
        $mode = $stat['mode'] & 0o777;
        if (($mode & 0o077) !== 0) {
            throw KeyError::permissions($path, $mode);
        }
        $bytes = @file_get_contents($path);
        if ($bytes === false) {
            throw KeyError::io($path, error_get_last()['message'] ?? 'cannot read');
        }
        if (strlen($bytes) !== self::LENGTH) {
            throw KeyError::length($path);
        }

        return [self::fromBytes($bytes), false];
    }

    /** Raw key bytes, for the Sealer only. */
    public function bytes(): string
    {
        return $this->key->expose();
    }

    /** @return array<string, string> */
    public function __debugInfo(): array
    {
        return ['key' => '[redacted]'];
    }

    public function __serialize(): array
    {
        throw new LogicException('a MasterKey cannot be serialized');
    }

    public function __unserialize(array $data): void
    {
        throw new LogicException('a MasterKey cannot be unserialized');
    }

    private static function create(string $path): self
    {
        $dir = dirname($path);
        if ($dir !== '' && ! is_dir($dir) && ! @mkdir($dir, 0o777, true) && ! is_dir($dir)) {
            throw KeyError::io($path, error_get_last()['message'] ?? 'cannot create directory');
        }
        $key = sodium_crypto_aead_xchacha20poly1305_ietf_keygen();
        $old = umask(0o077);
        try {
            $f = @fopen($path, 'xb');
        } finally {
            umask($old);
        }
        if ($f === false) {
            throw KeyError::io($path, error_get_last()['message'] ?? 'cannot create');
        }
        try {
            if (! chmod($path, 0o600)
                || fwrite($f, $key) !== self::LENGTH
                || ! fflush($f)
                || ! fsync($f)) {
                throw KeyError::io($path, error_get_last()['message'] ?? 'cannot write');
            }
        } finally {
            fclose($f);
        }

        return self::fromBytes($key);
    }
}
