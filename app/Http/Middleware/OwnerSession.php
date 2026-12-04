<?php

declare(strict_types=1);

namespace App\Http\Middleware;

use App\Actions\Refusal;
use App\Actions\Sessions;
use App\Store\Store;
use App\Support\SafePath;
use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Lets the request through only with a live owner session (Rust `Owner` extractor, compat.md §5):
 * otherwise `401 unauthenticated`. The owner is left in the request attribute `owner`
 * (`{id, login, role}`).
 *
 * `owner:web` is the owner screens' variant (Rust `ui::Ctx`, contracts/ui-pages.md Auth): with no
 * owner yet a `303` to `/setup`; without a session a `GET` gets a `303` to `/login?next=…` (a
 * safe local path) and any other method a `303` to `/login`.
 */
final readonly class OwnerSession
{
    public const string ATTRIBUTE = 'owner';

    public function __construct(private Sessions $sessions, private Store $store) {}

    public function handle(Request $request, Closure $next, string $variant = 'api'): Response
    {
        $token = self::token($request);
        $owner = $token === null ? null : $this->sessions->owner($token);
        if ($owner === null) {
            if ($variant !== 'web') {
                throw Refusal::unauthenticated();
            }
            if ((int) $this->store->reader()->scalar('SELECT count(*) FROM users') === 0) {
                return redirect('/setup', 303);
            }
            if (in_array($request->getMethod(), ['GET', 'HEAD'], true)) {
                return redirect('/login?next='.SafePath::encode(SafePath::next($request->getRequestUri())), 303);
            }

            return redirect('/login', 303);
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
