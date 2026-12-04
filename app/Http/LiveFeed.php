<?php

declare(strict_types=1);

namespace App\Http;

use App\Audit\CanonicalJson;
use App\Clock\Clock;
use App\Recorder\LiveSnapshot;
use Closure;
use Generator;
use Illuminate\Http\StreamedEvent;

/**
 * The live stream of one shop (Rust `api::status::live`, compat.md §9), read from the recorder's
 * snapshot file every `pollMs`. It opens with each device, sorted by id: a `state` event, then a
 * `reading` event if it has one. After that a `state` event when a device's state changes and a
 * `reading` event for each new reading (a new `reading_no`). A `:` comment goes out after
 * `keepAliveMs` without events; the stream ends after `maxMs` (the browser reconnects).
 *
 * The sleep and the clock are injectable so a test can drive the polls.
 */
final readonly class LiveFeed
{
    private Closure $sleep;

    public function __construct(
        private LiveSnapshot $snapshot,
        private Clock $clock,
        ?Closure $sleep = null,
        private int $pollMs = 250,
        private int $keepAliveMs = 15_000,
        private int $maxMs = 600_000,
    ) {
        $this->sleep = $sleep ?? fn (int $ms) => $this->clock->sleep($ms);
    }

    /** @return Generator<int, StreamedEvent> */
    public function events(int $shopId): Generator
    {
        $start = $this->clock->monoMs();
        $quietSince = $start;
        /** @var array<int, array{state: string, reading_no: mixed}> $seen */
        $seen = [];
        while (true) {
            $sent = false;
            foreach (self::byDevice($this->snapshot->read($shopId)) as $id => $l) {
                if ((int) ($l['shop_id'] ?? $shopId) !== $shopId) {
                    continue;
                }
                $state = self::stateData($id, $l);
                $before = $seen[$id] ?? null;
                if ($before === null || $before['state'] !== $state) {
                    yield new StreamedEvent('state', $state);
                    $sent = true;
                }
                $no = $l['reading_no'] ?? null;
                if (($l['reading'] ?? null) !== null && ($before === null || $before['reading_no'] !== $no)) {
                    yield new StreamedEvent('reading', self::readingData($id, $l));
                    $sent = true;
                }
                $seen[$id] = ['state' => $state, 'reading_no' => $no];
            }
            $now = $this->clock->monoMs();
            if ($sent) {
                $quietSince = $now;
            } elseif ($now - $quietSince >= $this->keepAliveMs) {
                echo ": \n\n";
                if (ob_get_level() > 0) {
                    ob_flush();
                }
                flush();
                $quietSince = $now;
            }
            if ($now - $start >= $this->maxMs || connection_aborted()) {
                return;
            }
            ($this->sleep)($this->pollMs);
        }
    }

    /**
     * The snapshot's devices keyed and sorted by id.
     *
     * @param  array<string, mixed>|null  $snapshot
     * @return array<int, array<string, mixed>>
     */
    public static function byDevice(?array $snapshot): array
    {
        $out = [];
        foreach ($snapshot['devices'] ?? [] as $d) {
            if (is_array($d) && isset($d['device_id'])) {
                $out[(int) $d['device_id']] = $d;
            }
        }
        ksort($out);

        return $out;
    }

    /**
     * A snapshot reading with its numbers typed as Rust's `Reading` (floats keep `.0`).
     *
     * @param  array<string, mixed>  $r
     * @return array{ts_ms: int, power_w: float, voltage_v: ?float, current_a: ?float, relay_on: bool}
     */
    public static function reading(array $r): array
    {
        return [
            'ts_ms' => (int) $r['ts_ms'],
            'power_w' => (float) $r['power_w'],
            'voltage_v' => ($r['voltage_v'] ?? null) === null ? null : (float) $r['voltage_v'],
            'current_a' => ($r['current_a'] ?? null) === null ? null : (float) $r['current_a'],
            'relay_on' => (bool) $r['relay_on'],
        ];
    }

    private static function stateData(int $id, array $l): string
    {
        return CanonicalJson::encode([
            'device_id' => $id,
            'machine_id' => isset($l['machine_id']) ? (int) $l['machine_id'] : null,
            'state' => (string) $l['state'],
            'gap_cause' => $l['gap_cause'] ?? null,
            'since_ms' => (int) $l['since_ms'],
        ]);
    }

    private static function readingData(int $id, array $l): string
    {
        return CanonicalJson::encode(self::reading($l['reading']) + [
            'device_id' => $id,
            'machine_id' => isset($l['machine_id']) ? (int) $l['machine_id'] : null,
        ]);
    }
}
