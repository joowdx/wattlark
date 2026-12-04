<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Actions\FreeSpace;
use App\Clock\Clock;
use App\Drivers\Registry;
use App\Secrets\Sealer;
use App\Store\Store;
use Illuminate\Support\Facades\Log;
use Throwable;

use function Amp\async;

/**
 * The recorder process (the non-HTTP half of Rust `App::build`/`shutdown`): startup recovery,
 * heartbeat, writer, retention, storage watch and the supervisor, which reconciles the pollers
 * with the database every {@see RECONCILE_MS}. Everything runs as fibers on the Revolt loop.
 */
final class Recorder
{
    public const int RECONCILE_MS = 1000;

    private readonly Writer $writer;

    private readonly LiveState $live;

    private readonly Supervisor $supervisor;

    private readonly Retention $retention;

    private readonly StorageWatch $storage;

    private ?Heartbeat $heartbeat = null;

    private bool $started = false;

    private bool $stopped = false;

    public function __construct(
        private readonly Store $store,
        private readonly Clock $clock,
        Registry $registry,
        Sealer $sealer,
        NetDiag $netdiag,
        FreeSpace $free,
        LiveSnapshot $snapshot,
        int $writerWindowMs,
        private readonly string $version,
        ?Rediscovery $rediscovery = null,
    ) {
        $this->writer = new Writer($store, $writerWindowMs);
        $this->live = new LiveState($snapshot);
        $this->supervisor = new Supervisor(
            new PollerDeps($store, $clock, $registry, $this->writer, $this->live, $netdiag, $rediscovery ?? new Rediscovery),
            $sealer,
        );
        $this->retention = new Retention($store, $clock);
        $this->storage = new StorageWatch($store, $clock, $free);
    }

    public function start(): void
    {
        if ($this->started) {
            return;
        }
        $this->started = true;
        $run = Recovery::recover($this->store, $this->clock, $this->version);
        $this->heartbeat = new Heartbeat($this->store, $this->clock, $run);
        $this->heartbeat->start();
        $this->writer->start();
        $this->retention->start();
        $this->storage->start();
        $this->supervisor->reconcile();
        async(function (): void {
            $next = $this->clock->monoMs() + self::RECONCILE_MS;
            while (! $this->stopped) {
                $this->clock->sleepUntil($next);
                if ($this->stopped) {
                    return;
                }
                $this->reconcile();
                $mono = $this->clock->monoMs();
                $next = $next + self::RECONCILE_MS >= $mono ? $next + self::RECONCILE_MS : $mono + self::RECONCILE_MS;
            }
        });
    }

    /** Brings the pollers in line with the database now. */
    public function reconcile(): void
    {
        if ($this->stopped) {
            return;
        }
        try {
            $this->supervisor->reconcile();
        } catch (Throwable $e) {
            Log::warning('reconcile failed', ['error' => $e->getMessage()]);
        }
    }

    /** Stops the pollers, flushes the writer and writes the last heartbeat. The store stays open. */
    public function shutdown(): void
    {
        if (! $this->started || $this->stopped) {
            return;
        }
        $this->stopped = true;
        $this->supervisor->stopAll();
        try {
            $this->writer->stop();
        } catch (Throwable $e) {
            Log::warning('final flush failed', ['error' => $e->getMessage()]);
        }
        $this->retention->stop();
        $this->storage->stop();
        $this->heartbeat?->finish();
    }

    public function started(): bool
    {
        return $this->started && ! $this->stopped;
    }

    public function supervisor(): Supervisor
    {
        return $this->supervisor;
    }

    public function writer(): Writer
    {
        return $this->writer;
    }

    public function live(): LiveState
    {
        return $this->live;
    }

    public function storage(): StorageWatch
    {
        return $this->storage;
    }

    public function heartbeat(): ?Heartbeat
    {
        return $this->heartbeat;
    }
}
