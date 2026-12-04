<?php

declare(strict_types=1);

namespace App\Recorder;

use Amp\DeferredFuture;
use App\Clock\Clock;
use App\Drivers\Credentials;
use App\Drivers\DiscoveredPlug;
use App\Drivers\Discoverer;
use Illuminate\Contracts\Cache\Repository;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Log;
use Throwable;

/**
 * Finds plugs that changed address (port of `rediscovery.rs`, FR-010): at most one broadcast
 * scan per (shop, account) every {@see RESCAN_MS}, shared by every poller of that account. The
 * last scan sits in the file cache under `rediscover:<shop>:<account>`, tagged with this
 * recorder run so a restarted recorder scans afresh (Rust keeps it in memory). Concurrent callers
 * for one key wait for the scan in flight instead of starting their own.
 */
final class Rediscovery
{
    public const int REDISCOVER_AFTER_MS = 30_000;

    public const int RESCAN_MS = 60_000;

    public const int SCAN_TIMEOUT_MS = 5_000;

    /** api/scan.rs `BROADCAST`. */
    public const string BROADCAST = '255.255.255.255';

    private readonly string $run;

    /** @var array<string, DeferredFuture<list<DiscoveredPlug>>> */
    private array $inFlight = [];

    public function __construct(private readonly ?Repository $cache = null)
    {
        $this->run = bin2hex(random_bytes(8));
    }

    public static function key(int $shop, int $account): string
    {
        return "rediscover:{$shop}:{$account}";
    }

    /** @return list<DiscoveredPlug> */
    public function find(Clock $clock, int $shop, int $account, Discoverer $discoverer, Credentials $credentials): array
    {
        $key = self::key($shop, $account);
        if (isset($this->inFlight[$key])) {
            return $this->inFlight[$key]->getFuture()->await();
        }
        $cached = $this->cache()->get($key);
        if (is_array($cached) && ($cached['run'] ?? null) === $this->run
            && $clock->monoMs() - (int) $cached['mono'] < self::RESCAN_MS) {
            return array_map(
                static fn (array $f): DiscoveredPlug => new DiscoveredPlug($f[0], $f[1], $f[2]),
                $cached['found'],
            );
        }
        /** @var DeferredFuture<list<DiscoveredPlug>> $deferred */
        $deferred = new DeferredFuture;
        $this->inFlight[$key] = $deferred;
        try {
            try {
                $found = array_values($discoverer->discover(self::BROADCAST, $credentials, self::SCAN_TIMEOUT_MS));
            } catch (Throwable $e) {
                Log::warning('rediscovery scan failed', ['shop' => $shop, 'error' => $e->getMessage()]);
                $found = [];
            }
            Log::info('rediscovery scan', ['shop' => $shop, 'found' => count($found)]);
            try {
                $this->cache()->put($key, [
                    'run' => $this->run,
                    'mono' => $clock->monoMs(),
                    'found' => array_map(static fn (DiscoveredPlug $f): array => [$f->mac, $f->ip, $f->model], $found),
                ], intdiv(self::RESCAN_MS, 1000));
            } catch (Throwable $e) {
                Log::warning('rediscovery result not cached', ['error' => $e->getMessage()]);
            }
            $deferred->complete($found);

            return $found;
        } finally {
            unset($this->inFlight[$key]);
            if (! $deferred->isComplete()) {
                $deferred->complete([]);
            }
        }
    }

    private function cache(): Repository
    {
        return $this->cache ?? Cache::store('file');
    }
}
