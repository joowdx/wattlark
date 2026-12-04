<?php

declare(strict_types=1);

namespace App\Http;

use App\Store\Account;
use App\Store\AuditRow;
use App\Store\Device;
use App\Store\EventRow;
use App\Store\Machine;
use App\Store\Shop;

/** The stored rows as Rust serializes its structs: field declaration order, snake_case keys. */
final class Present
{
    public static function shop(Shop $s): array
    {
        return ['id' => $s->id, 'name' => $s->name, 'time_zone' => $s->timeZone, 'gap_threshold_s' => $s->gapThresholdS];
    }

    public static function machine(Machine $m): array
    {
        return ['id' => $m->id, 'shop_id' => $m->shopId, 'name' => $m->name, 'kind' => $m->kind, 'active' => $m->active, 'device_id' => $m->deviceId];
    }

    /** Never the password: only when it was set. */
    public static function account(Account $a): array
    {
        return ['id' => $a->id, 'shop_id' => $a->shopId, 'vendor' => $a->vendor, 'login' => $a->login, 'status' => $a->status, 'password_set_ms' => $a->passwordSetMs];
    }

    public static function device(Device $d): array
    {
        return [
            'id' => $d->id, 'shop_id' => $d->shopId, 'mac' => $d->mac, 'driver' => $d->driver, 'model' => $d->model,
            'account_id' => $d->accountId, 'last_ip' => $d->lastIp, 'enabled' => $d->enabled, 'machine_id' => $d->machineId,
        ];
    }

    public static function event(EventRow $e): array
    {
        return [
            'id' => $e->id, 'shop_id' => $e->shopId, 'device_id' => $e->deviceId, 'machine_id' => $e->machineId,
            'kind' => $e->kind, 'cause' => $e->cause, 'started_ms' => $e->startedMs, 'ended_ms' => $e->endedMs,
            'detail' => $e->detail, 'actor_user_id' => $e->actorUserId,
        ];
    }

    public static function audit(AuditRow $a): array
    {
        return [
            'seq' => $a->seq, 'ts_ms' => $a->tsMs, 'actor_user_id' => $a->actorUserId, 'shop_id' => $a->shopId,
            'entity' => $a->entity, 'entity_id' => $a->entityId, 'action' => $a->action, 'data' => $a->data,
        ];
    }

    /**
     * @param  list<object>  $rows
     * @return list<array<string, mixed>>
     */
    public static function all(callable $present, array $rows): array
    {
        return array_map($present, $rows);
    }
}
