<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\ShopRules;
use App\Http\LiveFeed;
use App\Store\Store;
use Symfony\Component\HttpFoundation\StreamedResponse;

/** `GET /api/shops/{id}/live`: server-sent events from LiveFeed, no end marker. */
final class LiveController extends ApiController
{
    public function __invoke(string $shop, Store $store, LiveFeed $feed): StreamedResponse
    {
        $shop = self::id($shop);
        ShopRules::require($store, $shop);

        return response()->eventStream(fn () => $feed->events($shop), endStreamWith: null);
    }
}
