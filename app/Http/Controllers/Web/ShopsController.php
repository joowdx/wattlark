<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Actions\CreateShop;
use App\Actions\Refusal;
use App\Actions\UpdateShop;
use App\Http\Middleware\OwnerSession;
use DateTimeZone;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

/** Shops (005 AS1-3, AS3-6): adding one, then its settings. */
final class ShopsController extends WebController
{
    private const array OLD = ['name', 'time_zone', 'gap_threshold_s'];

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

        return to_route('status', ['shop' => $shop->id], 303);
    }

    /** The shop's name, time zone and gap threshold; the values come from `currentShop`. */
    public function settings(Request $request, string $shop): Response
    {
        $this->shop($shop);

        return Inertia::render('Shops/Settings', [
            'time_zones' => self::zones(),
            'old' => array_intersect_key((array) $request->old(), array_flip(self::OLD)),
        ]);
    }

    /** A refusal names its field, so the page shows it beside that field (AS3-6). */
    public function update(Request $request, string $shop, UpdateShop $update): RedirectResponse
    {
        $id = $this->shop($shop)->id;
        $gap = trim((string) $request->input('gap_threshold_s', ''));
        if (! ctype_digit($gap) || strlen($gap) > 6) {
            throw Refusal::invalid('gap_threshold_s', 'gap threshold must be a whole number of seconds, 5–300');
        }
        $update->handle(
            self::owner($request),
            $id,
            (string) $request->input('name', ''),
            (string) $request->input('time_zone', ''),
            (int) $gap,
        );

        return to_route('shops.settings', ['shop' => $id], 303)->with('success', 'Settings saved.');
    }

    /** `POST /shops/{id}/settings`: the 005 form's target, kept for an open old tab. */
    public function updateAlias(Request $request, string $shop, UpdateShop $update): RedirectResponse
    {
        return $this->update($request, $shop, $update);
    }

    /** @return list<string> every IANA zone, `UTC` included */
    public static function zones(): array
    {
        return DateTimeZone::listIdentifiers();
    }
}
