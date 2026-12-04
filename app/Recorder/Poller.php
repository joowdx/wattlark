<?php

declare(strict_types=1);

namespace App\Recorder;

use Amp\Future;
use Illuminate\Support\Facades\Log;
use Throwable;

use function Amp\async;

/**
 * Runs one {@see PlugTracker} in its own fiber, one tick per {@see PlugTracker::POLL_MS} of
 * monotonic time (the loop of Rust `poller::run`). A late tick is followed by the next one a
 * full period later, never by a burst.
 */
final class Poller
{
    private bool $stopped = false;

    private ?Future $fiber = null;

    public function __construct(private readonly PollerDeps $deps, private readonly PlugTracker $tracker) {}

    public static function start(PollerDeps $deps, DeviceConf $conf): self
    {
        $p = new self($deps, new PlugTracker($deps, $conf));
        $p->fiber = async($p->run(...));

        return $p;
    }

    public function tracker(): PlugTracker
    {
        return $this->tracker;
    }

    public function update(DeviceConf $conf): void
    {
        $this->tracker->update($conf);
    }

    /** Stops after the current suspension; nothing more is written. */
    public function stop(): void
    {
        $this->stopped = true;
        $this->tracker->stop();
    }

    public function finished(): bool
    {
        return $this->fiber === null || $this->fiber->isComplete();
    }

    private function run(): void
    {
        $clock = $this->deps->clock;
        $next = $clock->monoMs();
        while (! $this->stopped) {
            $clock->sleepUntil($next);
            if ($this->stopped) {
                break;
            }
            try {
                $this->tracker->tick();
                $this->deps->live->publish($clock->wallMs());
            } catch (Throwable $e) {
                Log::error('poller tick failed', ['device' => $this->tracker->conf()->device, 'error' => $e->getMessage()]);
            }
            $now = $clock->monoMs();
            $next = $next + PlugTracker::POLL_MS >= $now ? $next + PlugTracker::POLL_MS : $now + PlugTracker::POLL_MS;
        }
    }
}
