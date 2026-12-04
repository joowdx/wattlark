<?php

declare(strict_types=1);

namespace App\Http\Middleware;

use App\Actions\Refusal;
use App\Actions\Sessions;
use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Lets the request through only with a live owner session (Rust `Owner` extractor, compat.md §5):
 * otherwise `401 unauthenticated`. The owner is left in the request attribute `owner`
 * (`{id, login, role}`).
 */
final readonly class OwnerSession
{
    public const string ATTRIBUTE = 'owner';

    public function __construct(private Sessions $sessions) {}

    public function handle(Request $request, Closure $next): Response
    {
        $token = self::token($request);
        $owner = $token === null ? null : $this->sessions->owner($token);
        if ($owner === null) {
            throw Refusal::unauthenticated();
        }
        $request->attributes->set(self::ATTRIBUTE, $owner);

        return $next($request);
    }

    /** The `wl_session` cookie, if present and not empty. */
    public static function token(Request $request): ?string
    {
        $t = $request->cookies->get(Sessions::COOKIE);

        return is_string($t) && $t !== '' ? $t : null;
    }

    /** The signed-in owner's user id (after this middleware). */
    public static function id(Request $request): int
    {
        return $request->attributes->get(self::ATTRIBUTE)['id'];
    }
}
