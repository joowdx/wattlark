<?php

namespace Tests\Support;

use App\Actions\FreeSpace;
use App\Clock\Clock;
use App\Clock\FakeClock;
use App\Domain\Mac;
use App\Drivers\Fake\FakeDriver;
use App\Drivers\Fake\FakeLan;
use App\Drivers\Fake\FakePlug;
use App\Drivers\Fake\PlugState;
use App\Drivers\Registry;
use App\Recorder\Fake\FakeFreeSpace;
use App\Recorder\Fake\FakeNetDiag;
use App\Recorder\NetDiag;
use App\Recorder\Recorder;
use App\Secrets\Sealer;
use App\Secrets\Secret;
use App\Store\Accounts;
use App\Store\Devices;
use App\Store\EventRow;
use App\Store\Machines;
use App\Store\NewDevice;
use App\Store\Shops;
use App\Store\Store;

use function Amp\delay;

/**
 * The recorder half of Rust tests/common `TestApp` (T040): a {@see Recorder} on the test's
 * FakeClock, a Registry over its FakeLan, a scripted NetDiag and a fake free-space reading, with
 * the writer committing every op at once (`writer_window: ZERO`).
 *
 * The clock, LAN and free space are ApiHelpers' when that trait is used too, so HTTP calls and
 * the recorder see the same world. The recorder starts on first use (`settle`, `step`, `flushWriter`,
 * `recorder`). The API never calls the recorder: `settle()` and `step()` reconcile first, which
 * is where an API change (register, disable, new password, …) reaches the pollers.
 */
trait RecorderHarness
{
    protected ?Recorder $recRecorder = null;

    protected ?FakeNetDiag $recDiag = null;

    protected ?FakeClock $recOwnClock = null;

    protected ?FakeLan $recOwnLan = null;

    protected ?FreeSpace $recOwnFree = null;

    /** Run by Laravel's setUpTraits: the recorder is stopped when the test ends. */
    protected function tearDownRecorderHarness(): void
    {
        $this->shutdown();
    }

    public function recClock(): FakeClock
    {
        if (property_exists($this, 'fakeClock') && $this->fakeClock !== null) {
            return $this->fakeClock;
        }

        return $this->recOwnClock ??= FakeClock::now();
    }

    public function recLan(): FakeLan
    {
        if (property_exists($this, 'fakeLan') && $this->fakeLan !== null) {
            return $this->fakeLan;
        }

        return $this->recOwnLan ??= new FakeLan;
    }

    /** Free space the recorder sees: ApiHelpers' `$fakeFree` (public `?int $bytes`) or our own. */
    public function recFree(): FreeSpace
    {
        if (property_exists($this, 'fakeFree') && $this->fakeFree !== null) {
            return $this->fakeFree;
        }

        return $this->recOwnFree ??= new FakeFreeSpace;
    }

    /** The scripted network diagnosis (kept across restarts, like Rust's shared FakeNetDiag). */
    public function diag(): FakeNetDiag
    {
        return $this->recDiag ??= new FakeNetDiag;
    }

    /** Binds the fakes the recorder resolves into the (possibly restarted) app. */
    public function bindRecorderFakes(): void
    {
        if (method_exists($this, 'bindFakes')) {
            $this->bindFakes();
        } else {
            $this->app->instance(Clock::class, $this->recClock());
            $this->app->instance(Registry::class, $this->recLan()->registry());
            $this->app->instance(FreeSpace::class, $this->recFree());
        }
        $this->app->instance(NetDiag::class, $this->diag());
        config(['wattlark.writer_window_ms' => 0]);
        $this->app->forgetInstance(Recorder::class);
    }

    /** The running recorder, started on first use. */
    public function recorder(): Recorder
    {
        if ($this->recRecorder === null) {
            $this->bindRecorderFakes();
            $this->recRecorder = $this->app->make(Recorder::class);
            $this->recRecorder->start();
        }

        return $this->recRecorder;
    }

    public function startRecorder(): Recorder
    {
        return $this->recorder();
    }

    /**
     * Reconciles, then waits (real time, 5 s cap) until every running poller has finished its
     * tick for the current monotonic time and the heartbeat has run every beat due by then; then
     * flushes the writer and the live snapshots (Rust `TestApp::settle`).
     */
    public function settle(): void
    {
        $rec = $this->recorder();
        $rec->reconcile();
        $this->waitForTicks($this->recClock()->monoMs(), false);
        $rec->writer()->flush();
        $rec->live()->publish($this->recClock()->wallMs());
    }

    /**
     * One poll period (Rust `TestApp::step`): a poller started by this step's reconcile first
     * ticks at the current time, as Rust's does when the API spawns it; then 1 s passes and every
     * poller ticks.
     */
    public function step(): void
    {
        $rec = $this->recorder();
        $rec->reconcile();
        $this->waitForTicks($this->recClock()->monoMs(), true);
        $this->recAdvance(1000);
        $this->settle();
    }

    public function runSecs(int $secs): void
    {
        for ($i = 0; $i < $secs; $i++) {
            $this->step();
        }
    }

    /** Commits everything the writer holds (Rust `TestApp::flush`; `flush` is taken by Pest). */
    public function flushWriter(): void
    {
        $this->recorder()->writer()->flush();
    }

    /** Stops the recorder (pollers, final flush, last heartbeat). The app keeps running. */
    public function shutdown(): void
    {
        $this->recRecorder?->shutdown();
        $this->recRecorder = null;
    }

    /** Stops the server, lets `$ms` pass, runs `$whileDown($dataDir)`, starts it again. */
    public function restartAfter(int $ms, ?callable $whileDown = null): void
    {
        $this->recorder();
        $this->shutdown();
        $this->recAdvance($ms);
        if ($whileDown !== null) {
            $whileDown($this->dataDir);
        }
        $this->restartApp();
        $this->recorder();
    }

    public function restart(): void
    {
        $this->restartAfter(0);
    }

    // ---- store-level fixtures (no HTTP) ----

    public function recStore(): Store
    {
        return $this->app->make(Store::class);
    }

    public function storeShop(string $name = 'Main', string $timeZone = 'Asia/Manila'): int
    {
        return Shops::create($this->recStore()->writer(), $name, $timeZone, $this->recClock()->wallMs())->id;
    }

    public function storeAccount(int $shop, string $login = Constants::TAPO_LOGIN, string $password = Constants::TAPO_PASSWORD): int
    {
        return Accounts::create(
            $this->recStore()->writer(),
            $this->app->make(Sealer::class),
            $shop,
            FakeDriver::VENDOR,
            $login,
            new Secret($password),
            $this->recClock()->wallMs(),
        )->id;
    }

    public function storeMachine(int $shop, string $name = 'Washer 1', string $kind = 'washer'): int
    {
        return Machines::create($this->recStore()->writer(), $shop, $name, $kind)->id;
    }

    /** A device row (enabled), assigned to `$machine` from now if given. */
    public function storeDevice(
        int $shop,
        int $account,
        string $mac,
        ?int $machine = null,
        ?string $ip = null,
        ?string $model = FakeDriver::MODEL,
        string $driver = FakeDriver::DRIVER,
    ): int {
        $db = $this->recStore()->writer();
        $now = $this->recClock()->wallMs();
        $id = Devices::create($db, new NewDevice($shop, Mac::parse($mac), $driver, $account, $model, $ip), $now);
        if ($machine !== null) {
            Machines::open($db, $shop, $machine, $id, $now);
        }

        return $id;
    }

    /**
     * `register_plug` at the store level: shop "Main", a Tapo account, "Washer 1", a fake plug
     * at PLUG_IP and its device on that machine.
     *
     * @return object{shop: int, account: int, machine: int, device: int, plug: FakePlug}
     */
    public function storePlug(string $ip = Constants::PLUG_IP, string $mac = Constants::PLUG_MAC): object
    {
        $shop = $this->storeShop();
        $account = $this->storeAccount($shop);
        $machine = $this->storeMachine($shop);
        $plug = $this->recLan()->add($ip, new PlugState($mac, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD));
        $device = $this->storeDevice($shop, $account, $mac, $machine, $ip);

        return (object) ['shop' => $shop, 'account' => $account, 'machine' => $machine, 'device' => $device, 'plug' => $plug];
    }

    /** @return list<EventRow> every event of a device, oldest first */
    public function eventsFor(int $device): array
    {
        return array_map(
            EventRow::fromRow(...),
            $this->recStore()->reader()->select('SELECT * FROM events WHERE device_id = ? ORDER BY id', [$device]),
        );
    }

    /** @return list<EventRow> events of one kind for a shop, oldest first */
    public function shopEvents(int $shop, string $kind): array
    {
        return array_map(
            EventRow::fromRow(...),
            $this->recStore()->reader()->select('SELECT * FROM events WHERE shop_id = ? AND kind = ? ORDER BY id', [$shop, $kind]),
        );
    }

    /** Newest reading timestamp of a device. */
    public function lastReadingMs(int $device): int
    {
        return (int) $this->recStore()->reader()->selectOne('SELECT max(ts_ms) AS m FROM readings WHERE device_id = ?', [$device])->m;
    }

    private function recAdvance(int $ms): void
    {
        if (method_exists($this, 'advance') && property_exists($this, 'fakeClock') && $this->fakeClock !== null) {
            $this->advance($ms);
        } else {
            $this->recClock()->advance($ms);
        }
    }

    /**
     * Runs the event loop until the heartbeat is due after `$target` and every running poller
     * (with `$newOnly`: every poller that has not ticked yet) has ticked at `$target` or later.
     */
    private function waitForTicks(int $target, bool $newOnly): void
    {
        $rec = $this->recorder();
        $deadline = hrtime(true) + 5_000_000_000;
        while (true) {
            $ticks = [];
            $done = $newOnly || ($rec->heartbeat()?->nextDueMono() ?? PHP_INT_MAX) > $target;
            foreach ($rec->supervisor()->running() as $id) {
                $t = $rec->live()->get($id)['tick_mono'] ?? PHP_INT_MIN;
                $ticks[$id] = $t;
                if ($newOnly ? $t === PHP_INT_MIN : $t < $target) {
                    $done = false;
                }
            }
            if ($done) {
                return;
            }
            if (hrtime(true) > $deadline) {
                throw new \RuntimeException(sprintf(
                    'pollers did not settle at mono %d: heartbeat due %s, ticks %s',
                    $target,
                    $rec->heartbeat()?->nextDueMono() ?? 'none',
                    json_encode($ticks),
                ));
            }
            delay(0.0005);
        }
    }
}
