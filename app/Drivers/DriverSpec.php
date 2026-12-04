<?php

declare(strict_types=1);

namespace App\Drivers;

use Closure;

final readonly class DriverSpec
{
    /**
     * @param  string  $id  stored in devices.driver
     * @param  string  $vendor  vendor of the account it needs (vendor_accounts.vendor)
     * @param  list<string>  $models  device models (as reported by discovery) this driver handles
     * @param  Closure(DriverConfig): PlugDriver  $factory
     */
    public function __construct(
        public string $id,
        public string $vendor,
        public array $models,
        public Closure $factory,
    ) {}
}
