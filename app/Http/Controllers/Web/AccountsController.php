<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Actions\SetPassword;
use App\Secrets\Secret;
use App\Store\Accounts;
use App\Support\SafePath;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

/** Vendor accounts (contracts/ui-pages.md). */
final class AccountsController extends WebController
{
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
