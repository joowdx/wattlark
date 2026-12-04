<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Actions\Login;
use App\Actions\Logout;
use App\Http\Middleware\OwnerSession;
use App\Http\SessionCookie;
use App\Secrets\Secret;
use App\Store\Store;
use App\Support\SafePath;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

/**
 * Signing in and out (005 US6). A failed sign-in says the same thing for a wrong login or a wrong
 * password; after five in a minute from one address it says to wait. `next` is only ever a path
 * on this server.
 */
final readonly class LoginController
{
    public function __construct(private Store $store) {}

    public function show(Request $request): Response|RedirectResponse
    {
        if (! SetupController::hasOwner($this->store)) {
            return to_route('setup', status: 303);
        }
        $next = $request->query('next');

        return Inertia::render('Login', [
            'next' => is_string($next) && $next !== '' ? SafePath::next($next) : null,
        ]);
    }

    public function store(Request $request, Login $login): RedirectResponse
    {
        if (! SetupController::hasOwner($this->store)) {
            return to_route('setup', status: 303);
        }
        $r = $login->handle(
            (string) $request->server->get('REMOTE_ADDR', ''),
            (string) $request->input('login', ''),
            new Secret((string) $request->input('password', '')),
        );
        $next = $request->input('next');

        return redirect(SafePath::next(is_string($next) ? $next : null), 303)
            ->withCookie(SessionCookie::for($r['token']));
    }

    public function destroy(Request $request, Logout $logout): RedirectResponse
    {
        $logout->handle(OwnerSession::token($request));

        return to_route('login', status: 303)->withCookie(SessionCookie::clear());
    }
}
