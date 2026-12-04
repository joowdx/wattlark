<?php

declare(strict_types=1);

namespace App\Actions;

use App\Clock\Clock;
use App\Store\Audit;
use App\Store\AuditWrite;
use App\Store\Shop;
use App\Store\Shops;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Database\QueryException;

/** Rust `api::shops::create`. */
final readonly class CreateShop
{
    public function __construct(private Store $store, private Clock $clock) {}

    public function handle(int $actor, string $name, string $timeZone): Shop
    {
        ShopRules::check(Shops::checkName($name) ?? Shops::checkTimeZone($timeZone));
        $now = $this->clock->wallMs();

        return $this->store->transaction(function (ConnectionInterface $db) use ($actor, $name, $timeZone, $now): Shop {
            try {
                $shop = Shops::create($db, $name, $timeZone, $now);
            } catch (QueryException $e) {
                throw Store::isUniqueViolation($e, 'shops.name') ? ShopRules::nameTaken() : $e;
            }
            Audit::append($db, $now, new AuditWrite($actor, $shop->id, 'shop', $shop->id, 'create',
                ['name' => $shop->name, 'time_zone' => $shop->timeZone]));

            return $shop;
        });
    }
}
