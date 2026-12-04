<?php

declare(strict_types=1);

namespace App\Store;

use App\Domain\Mac;

/** `store::devices::NewDevice`. */
final readonly class NewDevice
{
    public function __construct(
        public int $shop,
        public Mac $mac,
        public string $driver,
        public int $account,
        public ?string $model = null,
        public ?string $ip = null,
    ) {}
}
