<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Domain\Action;
use App\Domain\ActionKind;
use App\Domain\EventKind;
use App\Domain\GapCause;
use App\Domain\GapTracker;
use App\Domain\Mac;
use App\Domain\Reading;
use App\Domain\ReadingError;
use App\Domain\Sample;
use App\Drivers\DeviceInfo;
use App\Drivers\DriverConfig;
use App\Drivers\DriverError;
use App\Drivers\DriverErrorKind;
use App\Drivers\PlugDriver;
use App\Drivers\Reading as Meter;
use App\Store\Accounts;
use App\Store\Audit;
use App\Store\AuditWrite;
use App\Store\CloseEvent;
use App\Store\Devices;
use App\Store\Events;
use App\Store\NewEvent;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Support\Facades\Log;
use Throwable;

/**
 * One device's poll state machine (the `Poller` struct of `poller.rs`): one `tick()` per poll
 * period, driven by {@see Poller} or stepped directly by a test. It needs no event loop of its
 * own; driver calls may suspend the calling fiber.
 */
final class PlugTracker
{
    public const int POLL_MS = 1000;

    public const int REQUEST_TIMEOUT_MS = 3000;

    public const int AUTH_RETRY_MS = 60_000;

    private ?PlugDriver $driver = null;

    private ?string $driverKey = null;

    private GapTracker $tracker;

    /** @var array{id: int, cause: GapCause, detail: string}|null */
    private ?array $gap = null;

    private ?int $relayOff = null;

    private ?TickError $lastErr = null;

    private ?int $authRetryAt = null;

    private ?bool $accountOk = null;

    /** @var array{int, int}|null mono and boot at the start of the previous tick */
    private ?array $prevClock = null;

    private ?int $failingSince = null;

    private ?Mac $wrongSeen = null;

    private bool $stopped = false;

    private bool $ticking = false;

    private ?DeviceConf $pendingConf = null;

    /** Starts witnessing now: a device that never answers gets a gap from this moment. */
    public function __construct(private readonly PollerDeps $deps, private DeviceConf $conf)
    {
        $mono = $deps->clock->monoMs();
        $wall = $deps->clock->wallMs();
        $this->tracker = new GapTracker($conf->gapThresholdMs, $mono, $wall);
        $this->publish(function (array $l) use ($wall): array {
            $l['state'] = 'recording';
            $l['since_ms'] = $wall;

            return $l;
        });
    }

    public function conf(): DeviceConf
    {
        return $this->conf;
    }

    /** A new configuration from the supervisor; applied between ticks. */
    public function update(DeviceConf $conf): void
    {
        if ($this->ticking) {
            $this->pendingConf = $conf;

            return;
        }
        $this->applyConf($conf);
    }

    /** Stops the poller: nothing more is written, not even by a tick in progress. */
    public function stop(): void
    {
        $this->stopped = true;
    }

    public function stopped(): bool
    {
        return $this->stopped;
    }

    public function tick(): void
    {
        if ($this->stopped) {
            return;
        }
        $this->ticking = true;
        try {
            $this->runTick();
        } catch (PollerStopped) {
        } finally {
            $this->ticking = false;
            if ($this->pendingConf !== null) {
                $conf = $this->pendingConf;
                $this->pendingConf = null;
                $this->applyConf($conf);
            }
        }
    }

    private function applyConf(DeviceConf $conf): void
    {
        if ($conf->connectionKey() !== $this->conf->connectionKey()) {
            $this->authRetryAt = null;
        }
        $this->tracker->setThreshold($conf->gapThresholdMs);
        $this->conf = $conf;
    }

    private function guard(): void
    {
        if ($this->stopped) {
            throw new PollerStopped;
        }
    }

    private function runTick(): void
    {
        $clock = $this->deps->clock;
        $start = [$clock->monoMs(), $clock->bootMs()];
        $backoff = $this->authRetryAt !== null && $start[0] < $this->authRetryAt;
        if ($backoff) {
            $result = $this->lastErr ?? TickError::driver(DriverError::auth());
        } else {
            try {
                $result = $this->poll();
            } catch (TickError $e) {
                $result = $e;
            }
        }
        $this->guard();
        $wall = $clock->wallMs();
        $mono = $clock->monoMs();
        $prev = $this->prevClock;
        $this->prevClock = $start;
        if ($prev !== null) {
            $slept = Heartbeat::sleptMs($start[0] - $prev[0], $start[1] - $prev[1]);
            if ($slept >= Heartbeat::STOPPED_MIN_MS && ! $this->tracker->gapOpen()) {
                $this->hostSlept($slept, $wall, $mono);
            }
        }
        if ($result instanceof TickError) {
            $this->onError($result, $backoff, $mono);
        } else {
            $this->onReading($result[0], $result[1], $wall, $mono);
        }
        $this->publish(function (array $l) use ($mono): array {
            $l['tick_mono'] = $mono;

            return $l;
        });
    }

    private function ensureDriver(): PlugDriver
    {
        $key = $this->conf->connectionKey();
        if ($this->driverKey !== $key) {
            $this->driver = null;
            $this->driverKey = $key;
        }
        if ($this->driver === null) {
            $ip = $this->conf->ip ?? throw TickError::noAddress();
            $credentials = $this->conf->credentials ?? throw TickError::noCredentials();
            $this->driver = $this->deps->registry->create(
                $this->conf->driver,
                new DriverConfig($ip, $credentials, self::REQUEST_TIMEOUT_MS),
            ) ?? throw TickError::driver(DriverError::protocol('unsupported driver'));
        }

        return $this->driver;
    }

    /** @return array{DeviceInfo, Meter} */
    private function poll(): array
    {
        $d = $this->ensureDriver();
        try {
            $info = $d->info();
            $meter = $d->read();
        } catch (DriverError $e) {
            throw TickError::driver($e);
        } catch (Throwable $e) {
            throw TickError::driver(DriverError::protocol($e->getMessage()));
        }
        try {
            $mac = Mac::parse($info->mac);
        } catch (Throwable) {
            throw TickError::driver(DriverError::protocol("bad MAC {$info->mac}"));
        }
        if (! $mac->equals($this->conf->mac)) {
            throw TickError::wrongDevice($mac);
        }

        return [$info, $meter];
    }

    private function event(EventKind $kind, ?GapCause $cause, int $started): NewEvent
    {
        return NewEvent::device($this->conf->shop, $this->conf->device, $this->conf->machine, $kind, $cause, $started);
    }

    private function hostSlept(int $slept, int $wall, int $mono): void
    {
        $e = $this->event(EventKind::Gap, GapCause::ServerStopped, min($this->tracker->lastOkWall(), $wall))
            ->with(endedMs: $wall, detail: 'server host was asleep for '.intdiv($slept, 1000).' s');
        try {
            $this->deps->writer->openEvent($e);
        } catch (WriterGone $err) {
            Log::warning('cannot record host sleep', ['device' => $this->conf->device, 'error' => $err->getMessage()]);
        }
        $this->tracker->rebase($mono, $wall);
    }

    private function onReading(DeviceInfo $info, Meter $meter, int $wall, int $mono): void
    {
        try {
            $reading = new Reading($wall, $meter->powerW, $meter->voltageV, $meter->currentA, $info->relayOn, $info->onTimeS);
        } catch (ReadingError $e) {
            $this->onError(TickError::driver(DriverError::protocol($e->getMessage())), false, $mono);

            return;
        }
        if (! $this->conf->modelKnown) {
            $this->fillModel($info->model, $wall);
        }
        $this->guard();
        try {
            $this->deps->writer->reading($this->conf->device, $this->conf->shop, $reading);
        } catch (WriterGone) {
            return;
        }
        $this->lastErr = null;
        $this->authRetryAt = null;
        $this->failingSince = null;
        $this->wrongSeen = null;
        if ($this->accountOk !== true) {
            $this->setAccountStatus(true, 'plug accepted the credentials', $wall);
        }
        foreach ($this->tracker->onOk(new Sample($mono, $wall, $info->relayOn, $info->onTimeS)) as $a) {
            $this->apply($a);
        }
        $state = $info->relayOn ? 'recording' : 'relay_off';
        $this->publish(function (array $l) use ($state, $wall, $reading): array {
            if ($l['state'] !== $state) {
                $l['since_ms'] = $wall;
            }
            $l['state'] = $state;
            $l['gap_cause'] = null;
            $l['last_reading'] = $reading;
            $l['reading_no']++;

            return $l;
        });
    }

    private function onError(TickError $e, bool $backoff, int $mono): void
    {
        $since = $this->failingSince ??= $mono;
        if (! $backoff) {
            if ($e->kind === TickError::DRIVER) {
                $this->driver = null;
            }
            Log::debug('poll failed', ['device' => $this->conf->device, 'error' => $e->detail()]);
            if ($e->isDriver(DriverErrorKind::Auth)) {
                $this->authRetryAt = $mono + self::AUTH_RETRY_MS;
                if ($this->accountOk !== false) {
                    $this->setAccountStatus(false, 'plug rejected the stored password', $this->deps->clock->wallMs());
                }
            }
            $this->lastErr = $e;
        }
        $a = $this->tracker->onFail($mono);
        if ($a !== null) {
            $this->apply($a);
        }
        if ($backoff) {
            return;
        }
        $rediscover = false;
        if ($e->kind === TickError::WRONG_DEVICE && $e->mac !== null) {
            if ($this->wrongSeen === null || ! $this->wrongSeen->equals($e->mac)) {
                $this->wrongDevice($e->mac);
            }
            $rediscover = true;
        } elseif ($e->kind === TickError::NO_ADDRESS || $e->isDriver(DriverErrorKind::Unreachable, DriverErrorKind::Timeout)) {
            $rediscover = $mono - $since >= Rediscovery::REDISCOVER_AFTER_MS;
        }
        if ($rediscover) {
            $this->rediscover();
        }
    }

    private function wrongDevice(Mac $mac): void
    {
        $this->guard();
        $now = $this->deps->clock->wallMs();
        $e = $this->event(EventKind::WrongDevice, null, $now)
            ->with(endedMs: $now, detail: "{$mac} answered at ".($this->conf->ip ?? '?'));
        try {
            $this->deps->writer->openEvent($e);
            $this->wrongSeen = $mac;
        } catch (WriterGone $err) {
            Log::warning('cannot record wrong device', ['device' => $this->conf->device, 'error' => $err->getMessage()]);
        }
    }

    private function rediscover(): void
    {
        $credentials = $this->conf->credentials;
        if ($credentials === null) {
            return;
        }
        $discoverer = $this->deps->registry->discoverer($this->conf->driver);
        if ($discoverer === null) {
            return;
        }
        $found = $this->deps->rediscovery->find(
            $this->deps->clock,
            $this->conf->shop,
            $this->conf->account,
            $discoverer,
            $credentials,
        );
        $this->guard();
        $new = null;
        foreach ($found as $f) {
            try {
                if (Mac::parse($f->mac)->equals($this->conf->mac)) {
                    $new = $f->ip;
                    break;
                }
            } catch (Throwable) {
            }
        }
        if ($new === null || $this->conf->ip === $new) {
            return;
        }
        $old = $this->conf->ip;
        $now = $this->deps->clock->wallMs();
        $device = $this->conf->device;
        $shop = $this->conf->shop;
        $e = $this->event(EventKind::AddressChanged, null, $now)
            ->with(endedMs: $now, detail: ($old ?? 'unknown')." → {$new}");
        try {
            $this->deps->store->transaction(function (ConnectionInterface $db) use ($device, $shop, $new, $old, $now, $e): void {
                Devices::setLastIp($db, $device, $new);
                Audit::append($db, $now, new AuditWrite(
                    actor: null,
                    shop: $shop,
                    entity: 'device',
                    entityId: $device,
                    action: 'address_change',
                    data: (object) ['old' => $old, 'new' => $new],
                ));
                Events::insert($db, $e);
            });
        } catch (Throwable $err) {
            Log::warning('cannot store new address', ['device' => $device, 'error' => $err->getMessage()]);

            return;
        }
        Log::info('plug found at a new address', ['device' => $device, 'old' => $old, 'new' => $new]);
        $this->conf = $this->conf->with(ip: $new);
        $this->authRetryAt = null;
        $this->publish(static fn (array $l): array => $l);
    }

    private function apply(Action $a): void
    {
        $this->guard();
        $w = $this->deps->writer;
        switch ($a->kind) {
            case ActionKind::OpenGap:
                [$cause, $detail] = $this->diagnose();
                $this->guard();
                try {
                    $id = $w->openEvent($this->event(EventKind::Gap, $cause, $a->atMs)->with(detail: $detail));
                    $this->gap = ['id' => $id, 'cause' => $cause, 'detail' => $detail];
                } catch (WriterGone $err) {
                    Log::warning('cannot open gap', ['device' => $this->conf->device, 'error' => $err->getMessage()]);
                }
                $this->publish(function (array $l) use ($cause, $a): array {
                    $l['state'] = 'gap';
                    $l['gap_cause'] = $cause->value;
                    $l['since_ms'] = $a->atMs;

                    return $l;
                });
                break;
            case ActionKind::CloseGap:
                $g = $this->gap;
                if ($g === null) {
                    return;
                }
                $this->gap = null;
                [$cause, $detail] = $a->detail === null
                    ? [null, null]
                    : [GapCause::PlugRestarted->value, "{$a->detail} (first diagnosed as {$g['cause']->value}: {$g['detail']})"];
                try {
                    $w->closeEvent(new CloseEvent($g['id'], $a->atMs, $cause, $detail));
                } catch (WriterGone) {
                }
                break;
            case ActionKind::Restarted:
                try {
                    $w->openEvent($this->event(EventKind::PlugRestarted, null, $a->atMs)
                        ->with(endedMs: $a->atMs, detail: (string) $a->detail));
                } catch (WriterGone) {
                }
                break;
            case ActionKind::RelayOff:
                try {
                    $this->relayOff = $w->openEvent($this->event(EventKind::RelayOff, null, $a->atMs)
                        ->with(detail: 'plug relay switched off'));
                } catch (WriterGone) {
                }
                break;
            case ActionKind::RelayOn:
                if ($this->relayOff !== null) {
                    $id = $this->relayOff;
                    $this->relayOff = null;
                    try {
                        $w->closeEvent(new CloseEvent($id, $a->atMs));
                    } catch (WriterGone) {
                    }
                }
                break;
        }
    }

    /** @return array{GapCause, string} */
    private function diagnose(): array
    {
        $e = $this->lastErr;
        if ($e?->kind === TickError::NO_CREDENTIALS) {
            return [GapCause::AuthFailed, 'stored password cannot be decrypted; enter it again'];
        }
        if ($e?->isDriver(DriverErrorKind::Auth)) {
            return [GapCause::AuthFailed, 'plug rejected the stored password; enter the new one'];
        }
        if ($e !== null && ($e->isDriver(DriverErrorKind::Protocol) || $e->kind === TickError::WRONG_DEVICE)) {
            return [GapCause::PlugError, $e->detail()];
        }
        $d = $this->deps->netdiag->diagnose($this->conf->ip);

        return [$d->cause(), $d->detail()];
    }

    private function setAccountStatus(bool $ok, string $reason, int $now): void
    {
        $this->guard();
        $status = $ok ? Accounts::STATUS_OK : Accounts::STATUS_NEEDS_PASSWORD;
        try {
            $changed = $this->deps->store->transaction(
                fn (ConnectionInterface $db): bool => Accounts::changeStatus($db, $now, $this->conf->account, $status, $reason),
            );
            if ($changed) {
                Log::info('account status changed', ['account' => $this->conf->account, 'status' => $status]);
            }
            $this->accountOk = $ok;
        } catch (Throwable $e) {
            Log::warning('cannot store account status', ['account' => $this->conf->account, 'error' => $e->getMessage()]);
        }
    }

    private function fillModel(string $model, int $now): void
    {
        $this->guard();
        $device = $this->conf->device;
        $shop = $this->conf->shop;
        try {
            $this->deps->store->transaction(function (ConnectionInterface $db) use ($device, $shop, $model, $now): void {
                if (Devices::fillModel($db, $device, $model)) {
                    Audit::append($db, $now, new AuditWrite(
                        actor: null,
                        shop: $shop,
                        entity: 'device',
                        entityId: $device,
                        action: 'update',
                        data: (object) ['model' => $model],
                    ));
                }
            });
            $this->conf = $this->conf->with(modelKnown: true);
        } catch (Throwable $e) {
            Log::warning('cannot store model', ['device' => $device, 'error' => $e->getMessage()]);
        }
    }

    /** @param  callable(array<string, mixed>): array<string, mixed>  $f */
    private function publish(callable $f): void
    {
        $conf = $this->conf;
        $now = $this->deps->clock->wallMs();
        $this->deps->live->update(
            $conf->device,
            static fn (): array => [
                'shop' => $conf->shop,
                'machine' => $conf->machine,
                'state' => 'recording',
                'gap_cause' => null,
                'since_ms' => $now,
                'ip' => null,
                'last_reading' => null,
                'reading_no' => 0,
                'tick_mono' => PHP_INT_MIN,
            ],
            static function (array $l) use ($conf, $f): array {
                $l['ip'] = $conf->ip;
                $l['machine'] = $conf->machine;

                return $f($l);
            },
        );
    }
}
