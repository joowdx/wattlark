<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\CreateShop;
use App\Actions\UpdateShop;
use App\Http\ApiResponse;
use App\Http\JsonBody;
use App\Http\Present;
use App\Store\Shops;
use App\Store\Store;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/** Rust `api::shops`. */
final class ShopsController extends ApiController
{
    public function index(Store $store): Response
    {
        return ApiResponse::ordered(Present::all(Present::shop(...), Shops::list($store->reader())));
    }

    public function store(Request $request, CreateShop $create): Response
    {
        $b = JsonBody::of($request);
        $shop = $create->handle(self::owner($request), $b->string('name'), $b->string('time_zone'));

        return ApiResponse::ordered(Present::shop($shop), 201);
    }

    public function update(Request $request, string $id, UpdateShop $update): Response
    {
        $id = self::id($id);
        $b = JsonBody::of($request);
        $shop = $update->handle(self::owner($request), $id, $b->optString('name'), $b->optString('time_zone'), $b->optInt('gap_threshold_s'));

        return ApiResponse::ordered(Present::shop($shop));
    }
}
