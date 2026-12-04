<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Domain\Mac;
use App\Drivers\Credentials;

/**
 * What a poller needs to know about its device (Rust `poller::DeviceConf`). The credentials hold
 * the decrypted password; never log this object.
 */
final readonly class DeviceConf
{
    public function __construct(
        public int $device,
        public int $shop,
        public ?int $machine,
        public Mac $mac,
        public string $driver,
        public int $account,
        public bool $modelKnown,
        public ?string $ip,
        public ?Credentials $credentials,
        public int $gapThresholdMs,
    ) {}

    /** A copy with the named fields replaced. */
    public function with(mixed ...$changes): self
    {
        return new self(...[...get_object_vars($this), ...$changes]);
    }

    /**
     * Driver, address and credentials: a change means a new driver connection and a fresh auth
     * attempt. The password enters only as its SHA-256.
     */
    public function connectionKey(): string
    {
        $c = $this->credentials;

        return hash('sha256', implode("\0", [
            $this->driver,
            $this->ip ?? "\1",
            $c === null ? "\1" : $c->login."\0".hash('sha256', $c->exposePassword()),
        ]));
    }

    /** @return array<string, mixed> */
    public function __debugInfo(): array
    {
        $vars = get_object_vars($this);
        $vars['credentials'] = $this->credentials === null ? null : '[redacted]';

        return $vars;
    }
}
