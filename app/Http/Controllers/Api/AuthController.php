<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\Login;
use App\Actions\Logout;
use App\Actions\Setup;
use App\Http\ApiResponse;
use App\Http\JsonBody;
use App\Http\Middleware\OwnerSession;
use App\Http\SessionCookie;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/** Rust `api::auth`: setup, login, logout, me. */
final class AuthController extends ApiController
{
    public function setup(Request $request, Setup $setup): Response
    {
        $b = JsonBody::of($request);
        $r = $setup->handle($b->string('login'), $b->secret('password'));

        return self::signedIn(201, $r);
    }

    public function login(Request $request, Login $login): Response
    {
        $b = JsonBody::of($request);
        $r = $login->handle((string) $request->server->get('REMOTE_ADDR', ''), $b->string('login'), $b->secret('password'));

        return self::signedIn(200, $r);
    }

    public function logout(Request $request, Logout $logout): Response
    {
        $logout->handle(OwnerSession::token($request));
        $r = new Response('', 204);
        $r->headers->setCookie(SessionCookie::clear());

        return $r;
    }

    public function me(Request $request): Response
    {
        return ApiResponse::sorted(['user' => $request->attributes->get(OwnerSession::ATTRIBUTE)]);
    }

    /** @param array{user: array<string, mixed>, token: string} $r */
    private static function signedIn(int $status, array $r): Response
    {
        $response = ApiResponse::sorted(['user' => $r['user']], $status);
        $response->headers->setCookie(SessionCookie::for($r['token']));

        return $response;
    }
}
