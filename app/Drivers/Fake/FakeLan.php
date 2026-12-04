<?php

declare(strict_types=1);

namespace App\Drivers\Fake;

use Amp\DeferredFuture;
use App\Drivers\Credentials;
use App\Drivers\DiscoveredPlug;
use App\Drivers\DriverConfig;
use App\Drivers\DriverError;
use App\Drivers\DriverSpec;
use App\Drivers\Registry;

/**
 * A simulated LAN: IP → plug. Tests change a plug's state, move it to another IP, or make it
 * fail, while the server polls it. Passing the same instance around stands in for Rust's clones.
 */
final class FakeLan
{
    /** @var array<string, FakePlug> */
    private array $byIp = [];

    private bool $reachable = true;

    /** While true, scans wait (tests use it to overlap two scans). */
    private bool $scanHold = false;

    /** @var DeferredFuture<null>|null completed when the hold is lifted */
    private ?DeferredFuture $release = null;

    /** Scans currently waiting on the hold. */
    private int $scansHeld = 0;

    /** Scans started so far. */
    private int $scans = 0;

    /** @var array<string, true> plugs on another subnet: only a scan aimed at their IP reaches them */
    private array $beyondBroadcast = [];

    /** Holds scans until called again with false. */
    public function holdScans(bool $hold): void
    {
        $this->scanHold = $hold;
        if (! $hold && $this->release !== null) {
            $release = $this->release;
            $this->release = null;
            $release->complete();
        }
    }

    /** How many scans have been started. */
    public function scans(): int
    {
        return $this->scans;
    }

    /** How many scans are waiting on holdScans(). */
    public function scansHeld(): int
    {
        return $this->scansHeld;
    }

    /** Puts the plug at $ip on another subnet, where broadcast discovery does not reach it. */
    public function beyondBroadcast(string $ip): void
    {
        $this->beyondBroadcast[$ip] = true;
    }

    /** Adds a plug at $ip and returns its handle. */
    public function add(string $ip, PlugState $state): FakePlug
    {
        $plug = new FakePlug($state);
        $this->byIp[$ip] = $plug;
        ksort($this->byIp, SORT_STRING); // BTreeMap order

        return $plug;
    }

    /** Moves whatever is at $from to $to (DHCP gave it a new address). */
    public function movePlug(string $from, string $to): void
    {
        if (isset($this->byIp[$from])) {
            $plug = $this->byIp[$from];
            unset($this->byIp[$from]);
            $this->byIp[$to] = $plug;
            ksort($this->byIp, SORT_STRING);
        }
    }

    public function remove(string $ip): ?FakePlug
    {
        $plug = $this->byIp[$ip] ?? null;
        unset($this->byIp[$ip]);

        return $plug;
    }

    /** Whole LAN down (the server lost its network). */
    public function setReachable(bool $up): void
    {
        $this->reachable = $up;
    }

    public function plugAt(string $ip): ?FakePlug
    {
        if (! $this->reachable) {
            return null;
        }

        return $this->byIp[$ip] ?? null;
    }

    /** Registers the fake driver (fake.plug) and discoverer on $registry. */
    public function register(Registry $registry): void
    {
        $registry->register(new DriverSpec(
            id: FakeDriver::DRIVER,
            vendor: FakeDriver::VENDOR,
            models: [FakeDriver::MODEL],
            factory: fn (DriverConfig $config): FakeDriver => new FakeDriver($this, $config),
        ));
        $registry->registerDiscoverer(FakeDriver::VENDOR, new FakeDiscoverer($this));
    }

    public function registry(): Registry
    {
        $registry = new Registry;
        $this->register($registry);

        return $registry;
    }

    /**
     * The scan behind FakeDiscoverer::discover(): waits on the hold (suspending the fiber), then
     * answers from every plug the target reaches.
     *
     * @internal
     *
     * @return list<DiscoveredPlug>
     */
    public function scan(string $target, Credentials $credentials): array
    {
        $this->scans++;
        $this->scansHeld++;
        while ($this->scanHold) {
            $this->release ??= new DeferredFuture;
            $this->release->getFuture()->await();
        }
        $this->scansHeld--;

        if (! $this->reachable) {
            return [];
        }
        // A unicast target reaches only the plug at that address; broadcast reaches every plug
        // on this subnet.
        $broadcast = str_ends_with($target, '.255');
        $reached = array_filter(
            $this->byIp,
            fn (string $ip): bool => $broadcast ? ! isset($this->beyondBroadcast[$ip]) : $ip === $target,
            ARRAY_FILTER_USE_KEY,
        );
        $found = [];
        foreach ($reached as $ip => $plug) {
            $s = $plug->state();
            if ($s->login === $credentials->login && $s->password === $credentials->exposePassword()) {
                $found[] = new DiscoveredPlug($s->mac, (string) $ip, $s->model);
            }
        }
        // Like the Tapo discoverer: plugs answered but every one refused the credentials.
        if ($found === [] && $reached !== []) {
            throw DriverError::auth();
        }

        return $found;
    }
}
