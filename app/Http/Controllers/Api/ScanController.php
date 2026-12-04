<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\Scan;
use App\Http\ApiResponse;
use App\Http\JsonBody;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/** Rust `api::scan::scan`: `[{mac, ip, model, driver, registered_device_id}]` (FoundOut order). */
final class ScanController extends ApiController
{
    public function __invoke(Request $request, string $shop, Scan $scan): Response
    {
        $shop = self::id($shop);
        $b = JsonBody::of($request);

        return ApiResponse::ordered($scan->handle($shop, $b->int('account_id'), $b->optInt('timeout_s', unsigned: true), $b->optString('target')));
    }
}
