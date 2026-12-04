<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Domain\Mac;
use App\Drivers\DriverError;
use App\Drivers\DriverErrorKind;
use RuntimeException;

/** Why one poll failed (Rust `poller::TickError`). */
final class TickError extends RuntimeException
{
    public const string NO_ADDRESS = 'no_address';

    public const string NO_CREDENTIALS = 'no_credentials';

    public const string DRIVER = 'driver';

    public const string WRONG_DEVICE = 'wrong_device';

    private function __construct(
        public readonly string $kind,
        public readonly ?DriverError $driver = null,
        public readonly ?Mac $mac = null,
    ) {
        parent::__construct($this->detail());
    }

    public static function noAddress(): self
    {
        return new self(self::NO_ADDRESS);
    }

    public static function noCredentials(): self
    {
        return new self(self::NO_CREDENTIALS);
    }

    public static function driver(DriverError $e): self
    {
        return new self(self::DRIVER, $e);
    }

    public static function wrongDevice(Mac $mac): self
    {
        return new self(self::WRONG_DEVICE, mac: $mac);
    }

    public function detail(): string
    {
        return match ($this->kind) {
            self::NO_ADDRESS => 'no known address',
            self::NO_CREDENTIALS => 'stored password cannot be decrypted',
            self::DRIVER => $this->driver?->getMessage() ?? '',
            default => "device at this address has MAC {$this->mac}",
        };
    }

    public function isDriver(DriverErrorKind ...$kinds): bool
    {
        return $this->kind === self::DRIVER
            && ($kinds === [] || in_array($this->driver?->kind, $kinds, true));
    }
}
