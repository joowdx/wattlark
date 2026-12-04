<?php

declare(strict_types=1);

namespace App\Clock;

use function Amp\delay;

/**
 * The operating system's clocks.
 */
final class SystemClock implements Clock
{
    use SleepsOnMono;

    /** hrtime() at construction, in nanoseconds; mono counts from here. */
    private readonly int $startNs;

    public function __construct()
    {
        $this->startNs = hrtime(true);
    }

    public function wallMs(): int
    {
        return intdiv((int) (microtime(true) * 1_000_000), 1000);
    }

    /**
     * hrtime stops during sleep on both macOS (mach_absolute_time) and Linux (CLOCK_MONOTONIC).
     */
    public function monoMs(): int
    {
        return intdiv(hrtime(true) - $this->startNs, 1_000_000);
    }

    /**
     * Time since boot, including sleep (research.md R12). PHP has no CLOCK_BOOTTIME, so Linux
     * reads /proc/uptime and macOS computes wall − kern.boottime. macOS shifts kern.boottime
     * when the wall clock is set, so it is re-read on every call (once per 5 s heartbeat).
     * Falls back to mono when neither source is available, like the Rust clock_gettime error path.
     */
    public function bootMs(): int
    {
        if (PHP_OS_FAMILY === 'Linux') {
            $uptime = @file_get_contents('/proc/uptime');
            if (is_string($uptime) && preg_match('/^(\d+(?:\.\d+)?)/', $uptime, $m) === 1) {
                return (int) round((float) $m[1] * 1000);
            }
        } elseif (PHP_OS_FAMILY === 'Darwin') {
            $boottimeMs = self::darwinBoottimeMs();
            if ($boottimeMs !== null) {
                return $this->wallMs() - $boottimeMs;
            }
        }

        return $this->monoMs();
    }

    public function sleepUntil(int $monoTargetMs): void
    {
        $wait = max(0, $monoTargetMs - $this->monoMs());
        delay($wait / 1000);
    }

    /**
     * kern.boottime as epoch ms, parsed from `{ sec = N, usec = M } ...`.
     * Spawning sysctl blocks the event loop for a few ms; PHP has no sysctl binding without FFI.
     */
    private static function darwinBoottimeMs(): ?int
    {
        $out = @shell_exec('/usr/sbin/sysctl -n kern.boottime 2>/dev/null');
        if (! is_string($out) || preg_match('/sec\s*=\s*(\d+),\s*usec\s*=\s*(\d+)/', $out, $m) !== 1) {
            return null;
        }

        return (int) $m[1] * 1000 + intdiv((int) $m[2], 1000);
    }
}
