<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\AddMachine;
use App\Actions\AssignPlug;
use App\Actions\ShopRules;
use App\Actions\UpdateMachine;
use App\Http\ApiResponse;
use App\Http\JsonBody;
use App\Http\Present;
use App\Store\Machines;
use App\Store\Store;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/** Rust `api::machines`. */
final class MachinesController extends ApiController
{
    public function index(string $shop, Store $store): Response
    {
        $shop = self::id($shop);
        ShopRules::require($store, $shop);

        return ApiResponse::ordered(Present::all(Present::machine(...), Machines::list($store->reader(), $shop)));
    }

    public function store(Request $request, string $shop, AddMachine $add): Response
    {
        $shop = self::id($shop);
        $b = JsonBody::of($request);
        $m = $add->handle(self::owner($request), $shop, $b->string('name'), $b->string('kind'));

        return ApiResponse::ordered(Present::machine($m), 201);
    }

    public function update(Request $request, string $id, UpdateMachine $update): Response
    {
        $id = self::id($id);
        $b = JsonBody::of($request);
        $m = $update->handle(self::owner($request), $id, $b->optString('name'), $b->optBool('active'));

        return ApiResponse::ordered(Present::machine($m));
    }

    public function device(Request $request, string $id, AssignPlug $assign): Response
    {
        $id = self::id($id);
        $b = JsonBody::of($request);
        $m = $assign->handle(self::owner($request), $id, $b->optInt('device_id'));

        return ApiResponse::ordered(Present::machine($m));
    }
}
