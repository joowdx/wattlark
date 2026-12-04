<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Domain\Reading;
use Illuminate\Support\Facades\Log;

/**
 * The recorder's in-memory view of each device (Rust `state::LiveState`), published to the web
 * process as one {@see LiveSnapshot} file per shop. Pollers update their entry every tick; the
 * supervisor adds `disabled` entries. Shops whose entries changed are rewritten by `publish()`.
 */
final class LiveState
{
    /**
     * @var array<int, array{shop: int, machine: ?int, state: string, gap_cause: ?string, since_ms: int,
     *                       ip: ?string, last_reading: ?Reading, reading_no: int, tick_mono: int}>
     */
    private array $devices = [];

    /** @var array<int, true> */
    private array $dirty = [];

    public function __construct(private readonly LiveSnapshot $snapshot) {}

    /**
     * @return array{shop: int, machine: ?int, state: string, gap_cause: ?string, since_ms: int,
     *               ip: ?string, last_reading: ?Reading, reading_no: int, tick_mono: int}|null
     */
    public function get(int $device): ?array
    {
        return $this->devices[$device] ?? null;
    }

    /**
     * Updates a device's entry, creating it from `$init` if absent.
     *
     * @param  callable(): array<string, mixed>  $init
     * @param  callable(array<string, mixed>): array<string, mixed>  $f
     */
    public function update(int $device, callable $init, callable $f): void
    {
        $before = $this->devices[$device] ?? null;
        $after = $f($before ?? $init());
        $this->devices[$device] = $after;
        // tick_mono is not published: a tick that changed nothing visible rewrites nothing.
        if ($before === null || self::entry($device, $before) !== self::entry($device, $after)) {
            $this->markDirty($after['shop']);
            if ($before !== null && $before['shop'] !== $after['shop']) {
                $this->markDirty($before['shop']);
            }
        }
    }

    /** Replaces a device's entry (Rust `announce`). */
    public function announce(int $device, array $live): void
    {
        $this->update($device, fn () => $live, fn () => $live);
    }

    public function remove(int $device): void
    {
        if (isset($this->devices[$device])) {
            $this->markDirty($this->devices[$device]['shop']);
            unset($this->devices[$device]);
        }
    }

    public function markDirty(int $shop): void
    {
        $this->dirty[$shop] = true;
    }

    /**
     * Rewrites the snapshot of every changed shop, plus `$alsoShops` (so a shop with no devices
     * still gets an empty file).
     *
     * @param  list<int>  $alsoShops
     */
    public function publish(int $writtenMs, array $alsoShops = []): void
    {
        foreach ($alsoShops as $shop) {
            $this->dirty[$shop] = true;
        }
        if ($this->dirty === []) {
            return;
        }
        $byShop = array_fill_keys(array_keys($this->dirty), []);
        foreach ($this->devices as $id => $l) {
            if (isset($byShop[$l['shop']])) {
                $byShop[$l['shop']][] = self::entry($id, $l);
            }
        }
        $this->dirty = [];
        foreach ($byShop as $shop => $devices) {
            try {
                $this->snapshot->write($shop, $writtenMs, $devices);
            } catch (\Throwable $e) {
                Log::warning('live snapshot not written', ['shop' => $shop, 'error' => $e->getMessage()]);
                $this->dirty[$shop] = true;
            }
        }
    }

    /** @return array<string, mixed> one device in the {@see LiveSnapshot} shape */
    private static function entry(int $id, array $l): array
    {
        return [
            'device_id' => $id,
            'machine_id' => $l['machine'],
            'shop_id' => $l['shop'],
            'state' => $l['state'],
            'gap_cause' => $l['gap_cause'],
            'since_ms' => $l['since_ms'],
            'ip' => $l['ip'],
            'reading_no' => $l['reading_no'],
            'reading' => $l['last_reading'] === null ? null : LiveSnapshot::reading($l['last_reading']),
        ];
    }
}
