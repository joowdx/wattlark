<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\AddAccount;
use App\Actions\SetPassword;
use App\Actions\ShopRules;
use App\Http\ApiResponse;
use App\Http\JsonBody;
use App\Http\Present;
use App\Store\Accounts;
use App\Store\Store;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/** Rust `api::accounts`. No response ever carries a password, sealed or not. */
final class AccountsController extends ApiController
{
    public function index(string $shop, Store $store): Response
    {
        $shop = self::id($shop);
        ShopRules::require($store, $shop);

        return ApiResponse::ordered(Present::all(Present::account(...), Accounts::list($store->reader(), $shop)));
    }

    public function store(Request $request, string $shop, AddAccount $add): Response
    {
        $shop = self::id($shop);
        $b = JsonBody::of($request);
        $a = $add->handle(self::owner($request), $shop, $b->string('vendor'), $b->string('login'), $b->secret('password'));

        return ApiResponse::ordered(Present::account($a), 201);
    }

    public function password(Request $request, string $id, SetPassword $set): Response
    {
        $id = self::id($id);
        $b = JsonBody::of($request);
        $a = $set->handle(self::owner($request), $id, $b->secret('password'));

        return ApiResponse::ordered(Present::account($a));
    }
}
