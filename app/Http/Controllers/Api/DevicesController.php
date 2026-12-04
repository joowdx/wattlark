<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\DisableDevice;
use App\Actions\EnableDevice;
use App\Actions\RegisterPlug;
use App\Actions\ShopRules;
use App\Http\ApiResponse;
use App\Http\JsonBody;
use App\Http\Present;
use App\Store\Devices;
use App\Store\Store;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/** Rust `api::devices`. */
final class DevicesController extends ApiController
{
    public function index(string $shop, Store $store): Response
    {
        $shop = self::id($shop);
        ShopRules::require($store, $shop);

        return ApiResponse::ordered(Present::all(Present::device(...), Devices::list($store->reader(), $shop)));
    }

    public function store(Request $request, string $shop, RegisterPlug $register): Response
    {
        $shop = self::id($shop);
        $b = JsonBody::of($request);
        $d = $register->handle(
            self::owner($request),
            $shop,
            $b->string('mac'),
            $b->string('driver'),
            $b->int('account_id'),
            $b->optString('ip'),
            $b->optInt('machine_id'),
        );

        return ApiResponse::ordered(Present::device($d), 201);
    }

    public function enable(Request $request, string $id, EnableDevice $enable): Response
    {
        return ApiResponse::ordered(Present::device($enable->handle(self::owner($request), self::id($id))));
    }

    public function disable(Request $request, string $id, DisableDevice $disable): Response
    {
        return ApiResponse::ordered(Present::device($disable->handle(self::owner($request), self::id($id))));
    }
}
