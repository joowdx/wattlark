<?php

declare(strict_types=1);

namespace App\Http\Middleware;

use Closure;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Vite;
use Symfony\Component\HttpFoundation\Response;

/**
 * The owner screens' headers (contracts/ui-pages.md Conventions, research R19): no caching, no
 * MIME sniffing, and a CSP that allows only this server's scripts and styles, plus inline styles
 * carrying this response's nonce (Radix, Inertia's progress bar). Global, so pages, redirects and
 * error pages of unknown addresses all get them; the JSON API keeps its own headers.
 */
final class SecurityHeaders
{
    public function handle(Request $request, Closure $next): Response
    {
        if ($request->is('api', 'api/*')) {
            return $next($request);
        }

        // A fresh nonce per response, also for a long-lived worker: the root view's meta tag and
        // `@vite` read it from here.
        $nonce = Vite::useCspNonce();
        $response = $next($request);

        $response->headers->set('Cache-Control', 'no-store');
        $response->headers->set('X-Content-Type-Options', 'nosniff');
        $response->headers->set('Content-Security-Policy', self::policy($nonce));

        return $response;
    }

    public static function policy(string $nonce): string
    {
        $dev = self::devServer();
        if ($dev !== null) {
            // `npm run dev` only: scripts, styles and the HMR socket come from Vite's server,
            // and the React refresh preamble is an inline script with the nonce.
            $ws = preg_replace('#^http#', 'ws', $dev);

            return "default-src 'self'; script-src 'self' $dev 'nonce-$nonce'; style-src 'self' $dev 'nonce-$nonce'; "
                ."connect-src 'self' $dev $ws; img-src 'self' $dev data:; font-src 'self' $dev; frame-ancestors 'none'";
        }

        return "default-src 'self'; script-src 'self'; style-src 'self' 'nonce-$nonce'; connect-src 'self'; "
            ."img-src 'self' data:; font-src 'self'; frame-ancestors 'none'";
    }

    /** The Vite dev server's origin while `npm run dev` runs (`public/hot`), else null. */
    private static function devServer(): ?string
    {
        if (! Vite::isRunningHot()) {
            return null;
        }
        $url = trim((string) @file_get_contents(public_path('hot')));

        return preg_match('#^https?://[^/\s]+#', $url, $m) === 1 ? $m[0] : null;
    }
}
