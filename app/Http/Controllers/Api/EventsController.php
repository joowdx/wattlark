<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\Refusal;
use App\Actions\ShopRules;
use App\Domain\EventKind;
use App\Domain\GapCause;
use App\Http\ApiResponse;
use App\Http\Present;
use App\Http\QueryParams;
use App\Store\Events;
use App\Store\Store;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/** Rust `api::events::list`: filtered, newest first, paged by `before_id`. */
final class EventsController extends ApiController
{
    public function __invoke(Request $request, Store $store): Response
    {
        $q = QueryParams::of($request);
        $shop = $q->required('shop_id');
        $machine = $q->int('machine_id');
        $device = $q->int('device_id');
        $from = $q->int('from_ms');
        $to = $q->int('to_ms');
        $before = $q->int('before_id');
        $limit = $q->int('limit') ?? SystemController::DEFAULT_LIMIT;
        if ($limit < 1 || $limit > SystemController::MAX_LIMIT) {
            throw Refusal::invalid('limit', 'must be 1 to '.SystemController::MAX_LIMIT);
        }
        $kind = $q->get('kind');
        if ($kind !== null && EventKind::tryFrom($kind) === null) {
            throw Refusal::invalid('kind', 'unknown kind');
        }
        $cause = $q->get('cause');
        if ($cause !== null && GapCause::tryFrom($cause) === null) {
            throw Refusal::invalid('cause', 'unknown cause');
        }
        ShopRules::require($store, $shop);

        return ApiResponse::ordered(array_map(
            Present::event(...),
            Events::list($store->reader(), $shop, $machine, $device, $kind, $cause, $from, $to, $before, $limit),
        ));
    }
}
