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
use stdClass;

/**
 * Rust `api::shops::update`. A new gap threshold reaches the pollers through the database: the
 * recorder reconciles from it each tick (Rust reloads them here).
 */
final readonly class UpdateShop
{
    public function __construct(private Store $store, private Clock $clock) {}

    public function handle(int $actor, int $id, ?string $name, ?string $timeZone, ?int $gapThresholdS): Shop
    {
        if ($name !== null) {
            ShopRules::check(Shops::checkName($name));
        }
        if ($timeZone !== null) {
            ShopRules::check(Shops::checkTimeZone($timeZone));
        }
        if ($gapThresholdS !== null) {
            ShopRules::check(Shops::checkGapThreshold($gapThresholdS));
        }
        $now = $this->clock->wallMs();

        return $this->store->transaction(function (ConnectionInterface $db) use ($actor, $id, $name, $timeZone, $gapThresholdS, $now): Shop {
            Shops::get($db, $id) ?? throw Refusal::notFound();
            try {
                $shop = Shops::update($db, $id, $name, $timeZone, $gapThresholdS) ?? throw Refusal::notFound();
            } catch (QueryException $e) {
                throw Store::isUniqueViolation($e, 'shops.name') ? ShopRules::nameTaken() : $e;
            }
            $data = new stdClass;
            if ($name !== null) {
                $data->name = $shop->name;
            }
            if ($timeZone !== null) {
                $data->time_zone = $shop->timeZone;
            }
            if ($gapThresholdS !== null) {
                $data->gap_threshold_s = $gapThresholdS;
            }
            Audit::append($db, $now, new AuditWrite($actor, $id, 'shop', $id, 'update', $data));

            return $shop;
        });
    }
}
