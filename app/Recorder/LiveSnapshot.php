<?php

namespace App\Recorder;

use App\Domain\Reading;

/**
 * Per-shop live state, written by the recorder each tick and read by the status API and the
 * SSE endpoint (research R6, data-model.md "Live snapshot"). Neither audited nor authoritative.
 *
 * File: <storage>/live/shop-<id>.json, replaced by write-then-rename so a reader never sees a
 * partial file. Shape:
 *
 *   { "written_ms": int, "devices": [ {
 *       "device_id": int, "machine_id": ?int, "shop_id": int,
 *       "state": "recording|gap|relay_off|disabled", "gap_cause": ?string, "since_ms": int,
 *       "ip": ?string, "reading_no": int,
 *       "reading": ?{ "ts_ms", "power_w", "voltage_v", "current_a", "relay_on" } } ] }
 *
 * Devices are sorted by device_id. `reading_no` counts readings since the recorder started, so
 * a reader can tell a new reading from the same one.
 */
final class LiveSnapshot
{
    public const STATES = ['recording', 'gap', 'relay_off', 'disabled'];

    private string $dir;

    public function __construct(?string $dir = null)
    {
        $this->dir = $dir ?? storage_path('live');
    }

    public function path(int $shopId): string
    {
        return $this->dir.'/shop-'.$shopId.'.json';
    }

    /**
     * @param  list<array<string, mixed>>  $devices  one entry per device of the shop, shape as above
     */
    public function write(int $shopId, int $writtenMs, array $devices): void
    {
        if (! is_dir($this->dir)) {
            @mkdir($this->dir, 0700, true);
        }
        usort($devices, fn (array $a, array $b) => $a['device_id'] <=> $b['device_id']);
        $json = json_encode(
            ['written_ms' => $writtenMs, 'devices' => array_values($devices)],
            JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE,
        );
        $tmp = $this->path($shopId).'.'.getmypid().'.tmp';
        file_put_contents($tmp, $json);
        rename($tmp, $this->path($shopId));
    }

    /** @return array{written_ms: int, devices: list<array<string, mixed>>}|null */
    public function read(int $shopId): ?array
    {
        $raw = @file_get_contents($this->path($shopId));
        if ($raw === false) {
            return null;
        }
        $data = json_decode($raw, true);

        return is_array($data) ? $data : null;
    }

    /** @return array<string, mixed>|null */
    public function device(int $shopId, int $deviceId): ?array
    {
        foreach ($this->read($shopId)['devices'] ?? [] as $d) {
            if ($d['device_id'] === $deviceId) {
                return $d;
            }
        }

        return null;
    }

    public function forget(int $shopId): void
    {
        @unlink($this->path($shopId));
    }

    /** The `reading` object as serde emits wattlark_core::Reading (on_time_s is skipped). */
    public static function reading(Reading $r): array
    {
        return [
            'ts_ms' => $r->tsMs,
            'power_w' => $r->powerW,
            'voltage_v' => $r->voltageV,
            'current_a' => $r->currentA,
            'relay_on' => $r->relayOn,
        ];
    }
}
