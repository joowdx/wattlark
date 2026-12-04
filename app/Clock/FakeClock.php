<?php

declare(strict_types=1);

namespace App\Clock;

use Amp\DeferredFuture;

/**
 * A clock that only moves when the test says so (port of Rust's ManualClock). PHP objects are
 * shared by handle, so passing the same instance around stands in for Rust's shared clones.
 */
final class FakeClock implements Clock
{
    use SleepsOnMono;

    private int $mono = 0;

    private int $boot = 0;

    /** @var list<array{int, DeferredFuture<null>}> sleepers: mono target and their wake-up */
    private array $waiters = [];

    /** Starts at the given wall time with mono = boot = 0. */
    public function __construct(private int $wall) {}

    /** Starts at the real current wall time (so database triggers that use the real clock agree). */
    public static function now(): self
    {
        return new self((new SystemClock)->wallMs());
    }

    /** Normal passage of time: all three clocks move. */
    public function advance(int $ms): void
    {
        $this->wall += $ms;
        $this->mono += $ms;
        $this->boot += $ms;
        $this->wake();
    }

    /** The host slept for $ms: wall and boot move, mono does not. */
    public function hostSleep(int $ms): void
    {
        $this->wall += $ms;
        $this->boot += $ms;
        $this->wake();
    }

    /** Someone set the wall clock by $deltaMs. */
    public function setWallBy(int $deltaMs): void
    {
        $this->wall += $deltaMs;
        $this->wake();
    }

    public function wallMs(): int
    {
        return $this->wall;
    }

    public function monoMs(): int
    {
        return $this->mono;
    }

    public function bootMs(): int
    {
        return $this->boot;
    }

    /** Suspends the calling fiber until advance() moves mono to or past the target. */
    public function sleepUntil(int $monoTargetMs): void
    {
        if ($this->mono >= $monoTargetMs) {
            return;
        }
        /** @var DeferredFuture<null> $deferred */
        $deferred = new DeferredFuture;
        $this->waiters[] = [$monoTargetMs, $deferred];
        $deferred->getFuture()->await();
    }

    private function wake(): void
    {
        $pending = [];
        foreach ($this->waiters as [$target, $deferred]) {
            if ($this->mono >= $target) {
                $deferred->complete();
            } else {
                $pending[] = [$target, $deferred];
            }
        }
        $this->waiters = $pending;
    }
}
