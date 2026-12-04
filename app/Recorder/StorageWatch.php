<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Actions\FreeSpace;
use App\Actions\StorageEstimate;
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
 * Storage watch (port of the storage half of `retention.rs`, FR-021): estimates how many days of
 * readings still fit on the disk from the last day's write rate; under {@see LOW_DAYS} it opens
 * one `storage_low` event per shop, and closes them once space is back. Checked at startup and
 * every {@see STORAGE_CHECK_MS}; `latest()` is the last result.
 */
final class StorageWatch
{
    public const int READING_BYTES = StorageEstimate::READING_BYTES;

    public const int LOW_DAYS = StorageEstimate::LOW_DAYS;

    public const int STORAGE_CHECK_MS = 3_600_000;

    private ?Storage $latest = null;

    private bool $stopped = false;

    public function __construct(
        private readonly Store $store,
        private readonly Clock $clock,
        private readonly FreeSpace $free,
    ) {}

    /** The shared estimate ({@see StorageEstimate}, also behind `/api/health`). */
    public static function estimate(Store $store, FreeSpace $free, int $nowMs): Storage
    {
        $safe = new class($free) implements FreeSpace
        {
            public function __construct(private readonly FreeSpace $inner) {}

            public function freeBytes(): ?int
            {
                try {
                    return $this->inner->freeBytes();
                } catch (Throwable) {
                    return null;
                }
            }
        };
        $e = StorageEstimate::estimate($store->reader(), $safe, $nowMs);
        if ($e['free_bytes'] === null) {
            Log::warning('cannot read free disk space');
        }

        return new Storage($e['free_bytes'], $e['bytes_per_day'], $e['days_left'], $e['low']);
    }

    public static function check(Store $store, FreeSpace $free, int $nowMs): Storage
    {
        $s = self::estimate($store, $free, $nowMs);
        $db = $store->writer();
        if ($s->low) {
            $shops = $db->select(
                "SELECT id FROM shops s WHERE NOT EXISTS (
                     SELECT 1 FROM events e
                     WHERE e.shop_id = s.id AND e.kind = 'storage_low' AND e.ended_ms IS NULL)",
                [],
                false,
            );
            if ($shops !== []) {
                $detail = sprintf(
                    '%d MB free, about %.1f days of readings left',
                    intdiv($s->freeBytes ?? 0, 1_000_000),
                    $s->daysLeft ?? 0.0,
                );
                Log::warning('storage low', ['detail' => $detail]);
                $store->transaction(function (ConnectionInterface $tx) use ($shops, $nowMs, $detail): void {
                    foreach ($shops as $shop) {
                        Events::insert($tx, new NewEvent(
                            shopId: (int) $shop->id,
                            deviceId: null,
                            machineId: null,
                            kind: EventKind::StorageLow->value,
                            cause: null,
                            startedMs: $nowMs,
                            detail: $detail,
                        ));
                    }
                });
            }
        } else {
            $open = (int) $db->selectOne(
                "SELECT count(*) AS n FROM events WHERE kind = 'storage_low' AND ended_ms IS NULL",
                [],
                false,
            )->n;
            if ($open > 0) {
                $db->update("UPDATE events SET ended_ms = ? WHERE kind = 'storage_low' AND ended_ms IS NULL", [$nowMs]);
                Log::info('storage no longer low');
            }
        }

        return $s;
    }

    public function latest(): ?Storage
    {
        return $this->latest;
    }

    public function remember(Storage $s): void
    {
        $this->latest = $s;
    }

    public function start(): void
    {
        async(function (): void {
            while (! $this->stopped) {
                try {
                    $this->latest = self::check($this->store, $this->free, $this->clock->wallMs());
                } catch (Throwable $e) {
                    Log::warning('storage check failed', ['error' => $e->getMessage()]);
                }
                $this->clock->sleep(self::STORAGE_CHECK_MS);
            }
        });
    }

    public function stop(): void
    {
        $this->stopped = true;
    }
}
