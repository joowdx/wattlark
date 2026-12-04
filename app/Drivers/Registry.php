<?php

declare(strict_types=1);

namespace App\Drivers;

use App\Drivers\Tapo\TapoP110Driver;

/** Factory of drivers keyed by devices.driver (e.g. tapo.p110m). Port of DriverRegistry. */
final class Registry
{
    /** @var array<string, DriverSpec> */
    private array $drivers = [];

    /** @var array<string, Discoverer> */
    private array $discoverers = [];

    /** The registry with every built-in driver. */
    public static function withDefaults(): self
    {
        $registry = new self;
        TapoP110Driver::register($registry);

        return $registry;
    }

    public function register(DriverSpec $spec): void
    {
        $this->drivers[$spec->id] = $spec;
        ksort($this->drivers, SORT_STRING); // BTreeMap order
    }

    public function registerDiscoverer(string $vendor, Discoverer $discoverer): void
    {
        $this->discoverers[$vendor] = $discoverer;
        ksort($this->discoverers, SORT_STRING);
    }

    /**
     * Every registered driver, by id.
     *
     * @return list<DriverSpec>
     */
    public function drivers(): array
    {
        return array_values($this->drivers);
    }

    public function isSupported(string $driver): bool
    {
        return isset($this->drivers[$driver]);
    }

    public function spec(string $driver): ?DriverSpec
    {
        return $this->drivers[$driver] ?? null;
    }

    public function create(string $driver, DriverConfig $config): ?PlugDriver
    {
        $spec = $this->drivers[$driver] ?? null;

        return $spec === null ? null : ($spec->factory)($config);
    }

    /** Discoverer for the vendor of $driver. */
    public function discoverer(string $driver): ?Discoverer
    {
        $spec = $this->drivers[$driver] ?? null;

        return $spec === null ? null : $this->vendorDiscoverer($spec->vendor);
    }

    public function vendorDiscoverer(string $vendor): ?Discoverer
    {
        return $this->discoverers[$vendor] ?? null;
    }

    /** Driver id for a discovered model, or null when no driver supports it. */
    public function driverForModel(string $vendor, string $model): ?string
    {
        foreach ($this->drivers as $spec) {
            if ($spec->vendor !== $vendor) {
                continue;
            }
            foreach ($spec->models as $m) {
                if (strcasecmp($m, $model) === 0) { // eq_ignore_ascii_case
                    return $spec->id;
                }
            }
        }

        return null;
    }
}
