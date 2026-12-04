<?php

declare(strict_types=1);

namespace App\Http\Middleware;

use App\Actions\Refusal;
use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Setup only from the server machine: `403 not_local` for any peer that is not a loopback address
 * (research.md R11). `wattlark:serve` listens only on loopback until an owner exists; this is the
 * defence in depth on the setup routes, checked before anything else (compat.md §5 order).
 */
final class LoopbackUntilOwner
{
    public function handle(Request $request, Closure $next): Response
    {
        if (! self::isLoopback((string) $request->server->get('REMOTE_ADDR', ''))) {
            throw Refusal::notLocal();
        }

        return $next($request);
    }

    /** 127.0.0.0/8, ::1 and IPv4-mapped loopback (Rust `IpAddr::is_loopback` after mapping). */
    public static function isLoopback(string $ip): bool
    {
        $ip = strtolower(trim($ip, '[]'));
        if (str_starts_with($ip, '::ffff:')) {
            $ip = substr($ip, 7);
        }
        if (filter_var($ip, FILTER_VALIDATE_IP, FILTER_FLAG_IPV4) !== false) {
            return str_starts_with($ip, '127.');
        }

        return filter_var($ip, FILTER_VALIDATE_IP, FILTER_FLAG_IPV6) !== false && inet_pton($ip) === inet_pton('::1');
    }
}
