<?php

declare(strict_types=1);

namespace App\Drivers\Fake;

use App\Drivers\Credentials;
use App\Drivers\Discoverer;

final class FakeDiscoverer implements Discoverer
{
    public function __construct(private readonly FakeLan $lan) {}

    /** $timeoutMs is ignored, as in Rust. */
    public function discover(string $target, Credentials $credentials, int $timeoutMs): array
    {
        return $this->lan->scan($target, $credentials);
    }
}
