<?php

declare(strict_types=1);

namespace App\Http\Middleware;

use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * CSRF check for the owner screens' POSTs (Rust `ui::csrf`, compat.md §5). Refused when
 * `Sec-Fetch-Site` is present and neither `same-origin` nor `none`; without it, when `Origin` is
 * present and what follows its `://` differs from `Host` (the scheme is ignored). Neither header: allowed. A
 * refusal is a 403 HTML page. Registered as the `origin` alias; the JSON API does not use it.
 */
final class OriginCheck
{
    public function handle(Request $request, Closure $next): Response
    {
        if ($request->getMethod() !== 'POST' || self::allowed($request)) {
            return $next($request);
        }

        return new Response(
            "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>Refused</title></head>"
            ."<body><h1>Refused</h1><p>This form was sent from another site, so it was refused.</p></body></html>\n",
            403,
            ['Content-Type' => 'text/html; charset=utf-8'],
        );
    }

    public static function allowed(Request $request): bool
    {
        $site = $request->headers->get('Sec-Fetch-Site');
        if ($site !== null) {
            return $site === 'same-origin' || $site === 'none';
        }
        $origin = $request->headers->get('Origin');
        if ($origin === null) {
            return true;
        }
        $at = strpos($origin, '://');
        $host = $request->headers->get('Host');

        return $at !== false && $host !== null && substr($origin, $at + 3) === $host;
    }
}
