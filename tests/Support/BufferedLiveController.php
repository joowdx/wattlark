<?php

declare(strict_types=1);

namespace Tests\Support;

use App\Actions\ShopRules;
use App\Http\Controllers\Api\ApiController;
use App\Http\LiveFeed;
use App\Store\Store;
use Illuminate\Http\Response;

/**
 * Browser tests only: the live feed's events as one plain response. `eventStream` flushes PHP's
 * output buffers after every event, and pest-plugin-browser's in-process server reads the
 * response from those buffers, so a streamed body would never reach the browser.
 */
final class BufferedLiveController extends ApiController
{
    public function __invoke(string $shop, Store $store, LiveFeed $feed): Response
    {
        $shop = self::id($shop);
        ShopRules::require($store, $shop);

        $body = '';
        foreach ($feed->events($shop) as $event) {
            $data = is_string($event->data) ? $event->data : json_encode($event->data, JSON_THROW_ON_ERROR);
            $body .= "event: {$event->event}\ndata: {$data}\n\n";
        }

        return new Response($body, 200, ['Content-Type' => 'text/event-stream', 'Cache-Control' => 'no-store']);
    }
}
