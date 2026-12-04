<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Actions\CreateShop;
use App\Http\Middleware\OwnerSession;
use DateTimeZone;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

/** Shops (005 AS1-3, AS3-4): adding one, then its settings. */
final readonly class ShopsController
{
    public function create(): Response
    {
        return Inertia::render('Shops/Create', ['time_zones' => self::zones()]);
    }

    public function store(Request $request, CreateShop $create): RedirectResponse
    {
        $shop = $create->handle(
            OwnerSession::id($request),
            (string) $request->input('name', ''),
            (string) $request->input('time_zone', ''),
        );

        return redirect("/shops/{$shop->id}/status", 303); // the status route lands with T084
    }

    /** @return list<string> every IANA zone, `UTC` included */
    public static function zones(): array
    {
        return DateTimeZone::listIdentifiers();
    }
}
