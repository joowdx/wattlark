<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Actions\Refusal;
use App\Actions\Setup;
use App\Http\Middleware\LoopbackUntilOwner;
use App\Http\SessionCookie;
use App\Secrets\Secret;
use App\Store\Store;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

/**
 * First run (005 AS1-1, AS1-2): the owner account, made only on the server machine. From the LAN
 * the page explains that and shows no form; once an owner exists it sends to sign-in.
 */
final readonly class SetupController
{
    public function __construct(private Store $store) {}

    public function show(Request $request): Response|RedirectResponse
    {
        if (self::hasOwner($this->store)) {
            return to_route('login', status: 303);
        }

        return Inertia::render('Setup', [
            'loopback' => LoopbackUntilOwner::isLoopback((string) $request->server->get('REMOTE_ADDR', '')),
        ]);
    }

    public function store(Request $request, Setup $setup): RedirectResponse
    {
        if (self::hasOwner($this->store)) {
            return to_route('login', status: 303);
        }
        $password = (string) $request->input('password', '');
        // Checked here, before anything is written (as the 005 form did).
        if (! hash_equals($password, (string) $request->input('password_confirmation', ''))) {
            throw Refusal::invalid('password_confirmation', 'The two passwords do not match.');
        }
        $r = $setup->handle((string) $request->input('login', ''), new Secret($password));

        return to_route('shops.create', status: 303)->withCookie(SessionCookie::for($r['token']));
    }

    public static function hasOwner(Store $store): bool
    {
        return (int) $store->reader()->scalar('SELECT count(*) FROM users') > 0;
    }
}
