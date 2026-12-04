<?php

declare(strict_types=1);

namespace App\Drivers\Fake;

use App\Drivers\DeviceInfo;
use App\Drivers\DriverConfig;
use App\Drivers\DriverError;
use App\Drivers\PlugDriver;
use App\Drivers\Reading;

/** Scripted driver for tests: polls whatever plug the FakeLan has at the configured IP. */
final class FakeDriver implements PlugDriver
{
    public const string DRIVER = 'fake.plug';

    public const string VENDOR = 'tplink';

    public const string MODEL = 'P110M';

    public function __construct(
        private readonly FakeLan $lan,
        private readonly DriverConfig $config,
    ) {}

    public function info(): DeviceInfo
    {
        $s = $this->connect()->state();

        return new DeviceInfo($s->mac, $s->model, $s->relayOn, $s->onTimeS);
    }

    public function read(): Reading
    {
        $s = $this->connect()->state();

        return new Reading(
            powerW: $s->relayOn ? $s->powerW : 0.0,
            voltageV: $s->voltageV,
            currentA: $s->relayOn ? $s->currentA : 0.0,
        );
    }

    private function connect(): FakePlug
    {
        $plug = $this->lan->plugAt($this->config->ip)
            ?? throw DriverError::unreachable("no answer from {$this->config->ip}");
        $s = $plug->state();
        $s->calls++;
        if ($s->failure !== null) {
            throw $s->failure->copy();
        }
        if ($s->login !== $this->config->credentials->login
            || $s->password !== $this->config->credentials->exposePassword()) {
            throw DriverError::auth();
        }

        return $plug;
    }
}
