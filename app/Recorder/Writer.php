<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Domain\Reading;
use App\Store\CloseEvent;
use App\Store\Events;
use App\Store\NewEvent;
use App\Store\Readings;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Support\Facades\Log;
use Revolt\EventLoop;
use Throwable;

/**
 * The single writer (port of `writer.rs`, research.md R1). Readings and event closes are queued
 * and committed together every `$windowMs` in one `BEGIN IMMEDIATE`; opening an event (or a
 * flush) commits everything queued at once, because the poller needs the event id. A batch that
 * fails is retried one op at a time, so one bad row costs only itself. A window of 0 commits
 * every op as it arrives (tests).
 *
 * Beyond Rust: the web process disables a device without stopping its poller first, so rows for
 * a device that is disabled by the time they commit are dropped (readings) or refused (event
 * opens).
 */
final class Writer
{
    /** @var list<array{0: 'reading', 1: int, 2: int, 3: Reading}|array{0: 'close', 1: CloseEvent}|array{0: 'open', 1: NewEvent}> */
    private array $pending = [];

    private ?string $timer = null;

    private bool $stopped = false;

    public function __construct(private readonly Store $store, private readonly int $windowMs) {}

    public function start(): void
    {
        if ($this->windowMs > 0 && $this->timer === null) {
            $this->timer = EventLoop::unreference(
                EventLoop::repeat($this->windowMs / 1000, function (): void {
                    $this->commitPending();
                }),
            );
        }
    }

    /** Commits what is queued and refuses further writes. */
    public function stop(): void
    {
        $this->flush();
        $this->stopped = true;
        if ($this->timer !== null) {
            EventLoop::cancel($this->timer);
            $this->timer = null;
        }
    }

    public function running(): bool
    {
        return ! $this->stopped;
    }

    public function reading(int $device, int $shop, Reading $reading): void
    {
        $this->enqueue(['reading', $device, $shop, $reading]);
    }

    public function closeEvent(CloseEvent $close): void
    {
        $this->enqueue(['close', $close]);
    }

    /** Inserts an event, committing everything queued before it; returns its id. */
    public function openEvent(NewEvent $event): int
    {
        if ($this->stopped) {
            throw new WriterGone;
        }
        $this->pending[] = ['open', $event];
        $results = $this->commitPending();
        $id = end($results);
        if (! is_int($id)) {
            Log::error('event insert failed', ['error' => $id instanceof Throwable ? $id->getMessage() : 'lost']);
            throw new WriterGone;
        }

        return $id;
    }

    /** Commits everything queued. */
    public function flush(): void
    {
        $this->commitPending();
    }

    /** @param  array{0: string, 1: mixed, 2?: mixed, 3?: mixed}  $op */
    private function enqueue(array $op): void
    {
        if ($this->stopped) {
            throw new WriterGone;
        }
        $this->pending[] = $op;
        if ($this->windowMs <= 0) {
            $this->commitPending();
        }
    }

    /**
     * Commits the queue. Returns one result per event open, in order: the id or the error.
     *
     * @return list<int|Throwable>
     */
    private function commitPending(): array
    {
        $ops = $this->pending;
        $this->pending = [];
        if ($ops === []) {
            return [];
        }
        try {
            return $this->applyAll($ops);
        } catch (Throwable $e) {
            Log::warning('batch failed; retrying one by one', ['error' => $e->getMessage()]);
        }
        $results = [];
        foreach ($ops as $op) {
            try {
                array_push($results, ...$this->applyAll([$op]));
            } catch (Throwable $e) {
                Log::error('write dropped', ['error' => $e->getMessage()]);
                if ($op[0] === 'open') {
                    $results[] = $e;
                }
            }
        }

        return $results;
    }

    /**
     * @param  list<array<int, mixed>>  $ops
     * @return list<int|Throwable>
     */
    private function applyAll(array $ops): array
    {
        return $this->store->transaction(function (ConnectionInterface $db) use ($ops): array {
            $enabled = [];
            $isEnabled = static function (?int $device) use ($db, &$enabled): bool {
                if ($device === null) {
                    return true;
                }

                return $enabled[$device] ??= (bool) ($db->selectOne(
                    'SELECT enabled FROM devices WHERE id = ?',
                    [$device],
                )?->enabled ?? false);
            };
            $ids = [];
            foreach ($ops as $op) {
                match ($op[0]) {
                    'reading' => $isEnabled($op[1]) ? Readings::insert($db, $op[1], $op[2], $op[3]) : null,
                    'close' => Events::close($db, $op[1]),
                    'open' => $ids[] = $isEnabled($op[1]->deviceId)
                        ? Events::insert($db, $op[1])
                        : new WriterGone,
                };
            }

            return $ids;
        });
    }
}
