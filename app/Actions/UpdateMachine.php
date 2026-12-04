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
use stdClass;

/** Rust `api::machines::update`: rename, or set active. */
final readonly class UpdateMachine
{
    public function __construct(private Store $store, private Clock $clock) {}

    public function handle(int $actor, int $id, ?string $name, ?bool $active): Machine
    {
        if ($name !== null) {
            AddMachine::checkName($name);
        }
        $now = $this->clock->wallMs();

        return $this->store->transaction(function (ConnectionInterface $db) use ($actor, $id, $name, $active, $now): Machine {
            $before = Machines::get($db, $id) ?? throw Refusal::notFound();
            try {
                $m = Machines::update($db, $id, $name, $active) ?? throw Refusal::notFound();
            } catch (QueryException $e) {
                throw Store::isUniqueViolation($e, 'machines.name') ? AddMachine::nameTaken() : $e;
            }
            $data = new stdClass;
            if ($name !== null) {
                $data->name = $m->name;
            }
            if ($active !== null) {
                $data->active = $active;
            }
            Audit::append($db, $now, new AuditWrite($actor, $before->shopId, 'machine', $id, 'update', $data));

            return $m;
        });
    }
}
