<?php

declare(strict_types=1);

namespace App\Actions;

use App\Clock\Clock;
use App\Store\Audit;
use App\Store\AuditWrite;
use App\Store\Machine;
use App\Store\Machines;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Database\QueryException;

/** Rust `api::machines::create`. */
final readonly class AddMachine
{
    public function __construct(private Store $store, private Clock $clock) {}

    public function handle(int $actor, int $shopId, string $name, string $kind): Machine
    {
        self::checkName($name);
        if (! in_array($kind, Machines::KINDS, true)) {
            throw Refusal::invalid('kind', 'kind must be washer or dryer');
        }
        ShopRules::require($this->store, $shopId);
        $now = $this->clock->wallMs();

        return $this->store->transaction(function (ConnectionInterface $db) use ($actor, $shopId, $name, $kind, $now): Machine {
            try {
                $m = Machines::create($db, $shopId, $name, $kind);
            } catch (QueryException $e) {
                throw Store::isUniqueViolation($e, 'machines.name') ? self::nameTaken() : $e;
            }
            Audit::append($db, $now, new AuditWrite($actor, $shopId, 'machine', $m->id, 'create',
                ['name' => $m->name, 'kind' => $m->kind]));

            return $m;
        });
    }

    public static function checkName(string $name): void
    {
        if (Store::trim($name) === '' || mb_strlen($name, 'UTF-8') > 100) {
            throw Refusal::invalid('name', 'name must be 1–100 characters');
        }
    }

    public static function nameTaken(): Refusal
    {
        return Refusal::conflict('name_taken', 'a machine with this name exists in this shop');
    }
}
