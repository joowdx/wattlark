<?php

declare(strict_types=1);

namespace App\Actions;

use App\Store\Shop;
use App\Store\ShopInvalid;
use App\Store\Shops;
use App\Store\Store;

/** The shop refusals shared by the shop actions and every action that names a shop. */
final class ShopRules
{
    public static function check(?ShopInvalid $e): void
    {
        if ($e !== null) {
            throw match ($e) {
                ShopInvalid::Name => Refusal::invalid('name', 'name must be 1–100 characters'),
                ShopInvalid::TimeZone => Refusal::invalid('time_zone', 'not an IANA time zone, e.g. Asia/Manila'),
                ShopInvalid::GapThreshold => Refusal::invalid('gap_threshold_s', 'must be 5–300 seconds'),
            };
        }
    }

    public static function nameTaken(): Refusal
    {
        return Refusal::conflict('name_taken', 'a shop with this name exists');
    }

    /** The shop, or `404 not_found` (Rust `shops::require`). */
    public static function require(Store $store, int $id): Shop
    {
        return Shops::get($store->reader(), $id) ?? throw Refusal::notFound();
    }
}
