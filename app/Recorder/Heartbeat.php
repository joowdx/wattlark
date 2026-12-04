<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Clock\Clock;
use App\Domain\EventKind;
use App\Store\Events;
use App\Store\NewEvent;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Support\Facades\Log;
use Throwable;

use function Amp\async;

/**
 * The run's heartbeat (Rust `clock::Run::spawn_heartbeat`, research.md R4): every
 * {@see HEARTBEAT_MS} it stamps `server_runs.heartbeat_ms`, and a wall-clock jump of more than
 * {@see CLOCK_JUMP_MS} against the boot clock is recorded as one `clock_adjusted` event per shop.
 */
final class Heartbeat
{
    public const int HEARTBEAT_MS = 5_000;

    /** A pause at least this long (server down, host asleep) is a `server_stopped` gap. */
    public const int STOPPED_MIN_MS = 10_000;

    public const int CLOCK_JUMP_MS = 60_000;

    private int $next;

    private bool $stopped = false;

    public function __construct(
        private readonly Store $store,
        private readonly Clock $clock,
        private readonly int $run,
    ) {
        $this->next = $clock->monoMs() + self::HEARTBEAT_MS;
    }

    /** Time the host slept between two readings: boot moved, mono did not. */
    public static function sleptMs(int $monoDelta, int $bootDelta): int
    {
        return $bootDelta - $monoDelta;
    }

    /** How far the wall clock was set, beyond the time that really passed. */
    public static function wallJumpMs(int $wallDelta, int $bootDelta): int
    {
        return $wallDelta - $bootDelta;
    }

    public function run(): int
    {
        return $this->run;
    }

    /** Monotonic time of the next heartbeat (Rust `Beat::next_due_mono`). */
    public function nextDueMono(): int
    {
        return $this->next;
    }

    public function start(): void
    {
        $prev = [$this->clock->wallMs(), $this->clock->bootMs()];
        $this->next = $this->clock->monoMs() + self::HEARTBEAT_MS;
        async(function () use ($prev): void {
            while (! $this->stopped) {
                $this->clock->sleepUntil($this->next);
                if ($this->stopped) {
                    return;
                }
                $now = [$this->clock->wallMs(), $this->clock->bootMs()];
                $jump = self::wallJumpMs($now[0] - $prev[0], $now[1] - $prev[1]);
                try {
                    $this->beat($now[0], $jump);
                } catch (Throwable $e) {
                    Log::warning('heartbeat not written', ['error' => $e->getMessage()]);
                }
                $prev = $now;
                $mono = $this->clock->monoMs();
                $this->next = $this->next + self::HEARTBEAT_MS >= $mono
                    ? $this->next + self::HEARTBEAT_MS
                    : $mono + self::HEARTBEAT_MS;
            }
        });
    }

    public function stop(): void
    {
        $this->stopped = true;
    }

    /** The last heartbeat, at shutdown. */
    public function finish(): void
    {
        $this->stop();
        try {
            $this->beat($this->clock->wallMs(), 0);
        } catch (Throwable $e) {
            Log::warning('final heartbeat not written', ['error' => $e->getMessage()]);
        }
    }

    private function beat(int $wall, int $jump): void
    {
        $this->store->transaction(function (ConnectionInterface $db) use ($wall, $jump): void {
            $db->update('UPDATE server_runs SET heartbeat_ms = ? WHERE id = ?', [$wall, $this->run]);
            if (abs($jump) <= self::CLOCK_JUMP_MS) {
                return;
            }
            Log::warning('wall clock changed', ['jump_ms' => $jump]);
            $secs = intdiv($jump, 1000);
            $detail = 'wall clock moved by '.($secs >= 0 ? '+' : '').$secs.' s';
            foreach ($db->select('SELECT id FROM shops ORDER BY id', [], false) as $shop) {
                Events::insert($db, new NewEvent(
                    shopId: (int) $shop->id,
                    deviceId: null,
                    machineId: null,
                    kind: EventKind::ClockAdjusted->value,
                    cause: null,
                    startedMs: $wall,
                    endedMs: $wall,
                    detail: $detail,
                ));
            }
        });
    }
}
