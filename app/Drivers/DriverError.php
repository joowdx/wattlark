<?php

declare(strict_types=1);

namespace App\Drivers;

use RuntimeException;
use Throwable;

/**
 * A driver or discoverer failure. Unreachable and Protocol carry a detail; the message matches
 * the Rust Display text ("authentication failed", "unreachable: …", "timed out", "protocol error: …").
 */
final class DriverError extends RuntimeException
{
    public function __construct(
        public readonly DriverErrorKind $kind,
        public readonly ?string $detail = null,
        ?Throwable $previous = null,
    ) {
        parent::__construct(match ($kind) {
            DriverErrorKind::Auth => 'authentication failed',
            DriverErrorKind::Unreachable => 'unreachable: '.$detail,
            DriverErrorKind::Timeout => 'timed out',
            DriverErrorKind::Protocol => 'protocol error: '.$detail,
        }, 0, $previous);
    }

    public static function auth(): self
    {
        return new self(DriverErrorKind::Auth);
    }

    public static function unreachable(string $detail): self
    {
        return new self(DriverErrorKind::Unreachable, $detail);
    }

    public static function timeout(): self
    {
        return new self(DriverErrorKind::Timeout);
    }

    public static function protocol(string $detail): self
    {
        return new self(DriverErrorKind::Protocol, $detail);
    }

    /** A fresh exception with the same kind and detail (Rust clones the error value). */
    public function copy(): self
    {
        return new self($this->kind, $this->detail);
    }

    /** Value equality, like Rust's PartialEq on DriverError. */
    public function equals(self $other): bool
    {
        return $this->kind === $other->kind && $this->detail === $other->detail;
    }
}
