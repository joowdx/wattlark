<?php

declare(strict_types=1);

namespace App\Clock;

/**
 * Injectable clocks. Production reads the OS clocks; tests drive a FakeClock.
 *
 * Three readings are kept apart (research.md R7, R12):
 * - wallMs: epoch time, stored in rows; can jump when someone sets the clock.
 * - monoMs: monotonic, stops while the host sleeps; used for thresholds and poll ticks.
 * - bootMs: monotonic, keeps running while the host sleeps; boot − mono growing means the
 *   host slept, wall − boot changing means the wall clock was set.
 *
 * Sleeping suspends the calling AMPHP fiber; it never blocks the event loop.
 */
interface Clock
{
    public function wallMs(): int;

    public function monoMs(): int;

    public function bootMs(): int;

    /** Returns once monoMs() >= $monoTargetMs. */
    public function sleepUntil(int $monoTargetMs): void;

    /** Sleeps until monoMs() has moved by $ms. */
    public function sleep(int $ms): void;
}
