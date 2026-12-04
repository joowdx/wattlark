<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Actions\AddAccount;
use App\Actions\SetPassword;
use App\Http\Present;
use App\Secrets\Secret;
use App\Store\Accounts;
use App\Support\SafePath;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

/** Vendor accounts (contracts/ui-pages.md; 005 AS3-5): add one, enter its password again. */
final class AccountsController extends WebController
{
    /** Never the password: its fields are not kept as old input either (WebError). */
    private const array OLD = ['vendor', 'login'];

    public function index(Request $request, string $shop): Response
    {
        $id = $this->shop($shop)->id;

        return Inertia::render('Accounts', [
            'accounts' => Present::all(Present::account(...), Accounts::list($this->store->reader(), $id)),
            'vendors' => Accounts::VENDORS,
            'old' => array_intersect_key((array) $request->old(), array_flip(self::OLD)),
        ]);
    }

    public function store(Request $request, string $shop, AddAccount $add): RedirectResponse
    {
        $id = $this->shop($shop)->id;
        $a = $add->handle(
            self::owner($request),
            $id,
            (string) $request->input('vendor', ''),
            (string) $request->input('login', ''),
            new Secret((string) $request->input('password', '')),
        );

        return redirect(route('accounts', ['shop' => $id], false)."#account-{$a->id}", 303)
            ->with('success', "Account {$a->login} added.");
    }

    /** `back` returns to the page that asked (the AS1-9 re-enter form on Plugs). */
    public function password(Request $request, string $id, SetPassword $set): RedirectResponse
    {
        $account = Accounts::get($this->store->reader(), self::id($id)) ?? throw new NotFoundHttpException;
        $set->handle(self::owner($request), $account->id, new Secret((string) $request->input('password', '')));
        $back = $request->input('back');
        $to = is_string($back) && $back !== '' ? SafePath::next($back) : "/shops/{$account->shopId}/accounts";

        return redirect($to, 303)->with('success', 'Password saved.');
    }

    /** `POST /accounts/{id}/password`: the 005 form's target, kept for an open old tab. */
    public function passwordAlias(Request $request, string $id, SetPassword $set): RedirectResponse
    {
        return $this->password($request, $id, $set);
    }
}
