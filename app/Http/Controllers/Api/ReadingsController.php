<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\Refusal;
use App\Clock\Clock;
use App\Http\ApiResponse;
use App\Http\QueryParams;
use App\Store\Store;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/**
 * Rust `api::readings::list`: raw readings over at most 24 h, or minute summaries when the range
 * starts before raw readings are kept. Rows go through `json!`, so their keys are sorted.
 */
final class ReadingsController extends ApiController
{
    public const int MAX_SPAN_MS = 86_400_000;

    public const int RAW_KEPT_MS = 365 * 86_400_000;

    public function __invoke(Request $request, Store $store, Clock $clock): Response
    {
        $q = QueryParams::of($request);
        $device = $q->required('device_id');
        $from = $q->required('from_ms');
        $to = $q->required('to_ms');
        if ($to <= $from) {
            throw Refusal::invalid('to_ms', 'must be after from_ms');
        }
        if ($to - $from > self::MAX_SPAN_MS) {
            throw Refusal::invalid('to_ms', 'the span is limited to 24 hours');
        }
        $db = $store->reader();
        if ($db->selectOne('SELECT id FROM devices WHERE id = ?', [$device]) === null) {
            throw Refusal::notFound();
        }
        if ($from < $clock->wallMs() - self::RAW_KEPT_MS) {
            $rows = array_map(static fn (object $r): array => [
                'minute_ms' => (int) $r->minute_ms,
                'samples' => (int) $r->samples,
                'power_avg_w' => (float) $r->power_avg_w,
                'power_min_w' => (float) $r->power_min_w,
                'power_max_w' => (float) $r->power_max_w,
                'voltage_avg_v' => $r->voltage_avg_v === null ? null : (float) $r->voltage_avg_v,
                'current_avg_a' => $r->current_avg_a === null ? null : (float) $r->current_avg_a,
                'energy_wh' => (float) $r->energy_wh,
                'relay_off_any' => (bool) $r->relay_off_any,
            ], $db->select(
                'SELECT minute_ms, samples, power_avg_w, power_min_w, power_max_w, voltage_avg_v,
                        current_avg_a, energy_wh, relay_off_any
                 FROM readings_minute WHERE device_id = ? AND minute_ms >= ? AND minute_ms < ?
                 ORDER BY minute_ms',
                [$device, $from, $to],
            ));
        } else {
            $rows = array_map(self::raw(...), $db->select(
                'SELECT ts_ms, power_w, voltage_v, current_a, relay_on
                 FROM readings WHERE device_id = ? AND ts_ms >= ? AND ts_ms < ? ORDER BY ts_ms',
                [$device, $from, $to],
            ));
        }

        return ApiResponse::sorted($rows);
    }

    /** A `readings` row as Rust's `Raw`. */
    public static function raw(object $r): array
    {
        return [
            'ts_ms' => (int) $r->ts_ms,
            'power_w' => (float) $r->power_w,
            'voltage_v' => $r->voltage_v === null ? null : (float) $r->voltage_v,
            'current_a' => $r->current_a === null ? null : (float) $r->current_a,
            'relay_on' => (bool) $r->relay_on,
        ];
    }
}
