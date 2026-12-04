<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Http\Middleware\HandleInertiaRequests;
use App\Store\Shops;
use App\Store\Store;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;

/** `GET /`: the last shop's status, else the first shop's, else adding a shop. */
final readonly class HomeController
{
    public function __construct(private Store $store) {}

    public function __invoke(Request $request): RedirectResponse
    {
        $shops = Shops::list($this->store->reader());
        if ($shops === []) {
            return to_route('shops.create', status: 303);
        }
        $last = $request->session()->get(HandleInertiaRequests::LAST_SHOP);
        $shop = $shops[0];
        foreach ($shops as $s) {
            if ($s->id === $last) {
                $shop = $s;
            }
        }

        return redirect("/shops/{$shop->id}/status", 303); // the status route lands with T084
    }
}
