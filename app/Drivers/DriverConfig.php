<?php

declare(strict_types=1);

namespace App\Drivers;

/** Everything a driver needs to reach one device. */
final readonly class DriverConfig
{
    public function __construct(
        public string $ip,
        public Credentials $credentials,
        /** Rust `Duration`, carried as milliseconds. */
        public int $timeoutMs,
    ) {}
}
