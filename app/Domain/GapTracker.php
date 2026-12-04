<?php

declare(strict_types=1);

namespace App\Domain;

/**
 * The per-device gap state machine (data-model.md State transitions, research.md R2). Pure: the
 * poller feeds it poll outcomes with timestamps and carries out the {@see Action}s it returns.
 */
final class GapTracker
{
    /** Relay at the last good reading; null until one is seen (with $lastOnTimeS, Rust's `last`). */
    private ?bool $lastRelayOn = null;

    /** On-time at the last good reading. */
    private ?int $lastOnTimeS = null;

    private bool $failedSinceOk = false;

    private bool $gapOpen = false;

    private bool $relayOffOpen = false;

    /**
     * A tracker for a poller started at ($monoMs, $wallMs); a device that never answers gets a
     * gap from that moment.
     */
    public function __construct(
        private int $thresholdMs,
        private int $lastOkMono,
        private int $lastOkWall,
    ) {}

    public function setThreshold(int $ms): void
    {
        $this->thresholdMs = $ms;
    }

    public function gapOpen(): bool
    {
        return $this->gapOpen;
    }

    public function relayOffOpen(): bool
    {
        return $this->relayOffOpen;
    }

    /** Wall time of the last good reading (or of the start). */
    public function lastOkWall(): int
    {
        return $this->lastOkWall;
    }

    /**
     * Witnessing resumes at ($monoMs, $wallMs) after the host slept: a `server_stopped` gap
     * already covers the time before, so a later gap must not start earlier.
     */
    public function rebase(int $monoMs, int $wallMs): void
    {
        $this->lastOkMono = $monoMs;
        $this->lastOkWall = $wallMs;
    }

    /**
     * A poll failed at $monoMs. Returns OpenGap once per outage, when the time since the last
     * good reading passes the threshold.
     */
    public function onFail(int $monoMs): ?Action
    {
        $this->failedSinceOk = true;
        if ($this->gapOpen || $monoMs - $this->lastOkMono <= $this->thresholdMs) {
            return null;
        }
        $this->gapOpen = true;

        return Action::openGap($this->lastOkWall);
    }

    /**
     * A poll succeeded.
     *
     * @return list<Action>
     */
    public function onOk(Sample $s): array
    {
        $out = [];
        $restart = $this->restartDetail($s);
        if ($this->gapOpen) {
            $out[] = Action::closeGap($s->wallMs, $restart);
        } elseif ($restart !== null) {
            $out[] = Action::restarted($s->wallMs, $restart);
        }
        if (! $s->relayOn && ! $this->relayOffOpen) {
            $this->relayOffOpen = true;
            $out[] = Action::relayOff($s->wallMs);
        } elseif ($s->relayOn && $this->relayOffOpen) {
            $this->relayOffOpen = false;
            $out[] = Action::relayOn($s->wallMs);
        }
        $this->lastOkMono = $s->monoMs;
        $this->lastOkWall = $s->wallMs;
        $this->lastRelayOn = $s->relayOn;
        $this->lastOnTimeS = $s->onTimeS;
        $this->failedSinceOk = false;
        $this->gapOpen = false;

        return $out;
    }

    /**
     * research.md R2: on-time went backwards, or is shorter than the time since the last
     * reading, while the relay was last seen on and is on now (no switch-off observed).
     */
    private function restartDetail(Sample $s): ?string
    {
        $prev = $this->lastOnTimeS;
        $now = $s->onTimeS;
        if ($this->lastRelayOn !== true || $prev === null || $now === null || ! $s->relayOn) {
            return null;
        }
        $elapsedMs = $s->monoMs - $this->lastOkMono;
        // Rust: i64::try_from(now).saturating_mul(1000).saturating_add(RESTART_SLACK_MS).
        $nowMs = $now > intdiv(PHP_INT_MAX, 1000) ? PHP_INT_MAX : $now * 1000;
        $nowMsSlack = $nowMs > PHP_INT_MAX - Witness::RESTART_SLACK_MS
            ? PHP_INT_MAX
            : $nowMs + Witness::RESTART_SLACK_MS;
        // `$now < $prev - 1` is Rust's `now + 1 < prev` without overflowing at PHP_INT_MAX.
        if (! ($now < $prev - 1 || $nowMsSlack < $elapsedMs)) {
            return null;
        }
        $seen = "plug on-time went from {$prev} s to {$now} s";
        if ($this->gapOpen) {
            return "{$seen} across the gap: power was lost or the plug was unplugged; a relay "
                .'switch-off while it was unreachable cannot be ruled out';
        }
        if ($this->failedSinceOk) {
            return "{$seen} while polls were failing: power was lost or the plug was unplugged; a "
                .'relay switch-off cannot be ruled out';
        }

        return "{$seen} between consecutive readings: power was lost briefly";
    }
}
