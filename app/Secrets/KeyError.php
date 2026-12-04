<?php

declare(strict_types=1);

namespace App\Secrets;

use RuntimeException;
use Throwable;

/** The master key file cannot be used; the server must refuse to start. */
final class KeyError extends RuntimeException
{
    public const string PERMISSIONS = 'permissions';

    public const string LENGTH = 'length';

    public const string IO = 'io';

    private function __construct(public readonly string $kind, string $message, ?Throwable $previous = null)
    {
        parent::__construct($message, 0, $previous);
    }

    public static function permissions(string $path, int $mode): self
    {
        return new self(self::PERMISSIONS, sprintf(
            'master key %s has permissions %o; it must be readable only by its owner (0600)', $path, $mode,
        ));
    }

    public static function length(string $path): self
    {
        return new self(self::LENGTH, "master key {$path} must be exactly 32 bytes");
    }

    public static function io(string $path, string $reason, ?Throwable $previous = null): self
    {
        return new self(self::IO, "master key {$path}: {$reason}", $previous);
    }
}
