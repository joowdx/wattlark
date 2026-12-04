<?php

declare(strict_types=1);

use Illuminate\Database\ConnectionInterface;
use Tests\Support\StoreHelpers;

// T015: port of crates/wattlark-server/tests/append_only.rs. The database itself refuses to change
// history (constitution II, data-model.md triggers).

pest()->use(StoreHelpers::class);

const APPEND_ONLY_DAY_MS = 86_400_000;

/** Runs `$sql`; returns the affected row count, or the error message. */
function aoExec(ConnectionInterface $db, string $sql): int|string
{
    try {
        return $db->affectingStatement($sql);
    } catch (Throwable $e) {
        return $e->getMessage();
    }
}

function aoOk(ConnectionInterface $db, string $sql): int
{
    $r = aoExec($db, $sql);
    expect($r)->toBeInt();

    return $r;
}

function aoErr(ConnectionInterface $db, string $sql, string $why = ''): string
{
    $r = aoExec($db, $sql);
    expect($r)->toBeString($why === '' ? "accepted: $sql" : $why);

    return $r;
}

/** The owner (audit seq 1), a shop, an account and a device; returns [db, now]. */
function aoFixture(object $t): array
{
    $store = $t->openStore();
    $now = $t->nowMs();
    $t->setupOwnerInStore($store, $now);
    $db = $store->writer();
    aoOk($db, "INSERT INTO shops (id, name, time_zone, created_ms) VALUES (1, 'A', 'Asia/Manila', $now)");
    aoOk($db, "INSERT INTO vendor_accounts (id, shop_id, vendor, login, password_ct, password_nonce, password_set_ms) VALUES (1, 1, 'tplink', 'x@y', x'00', zeroblob(24), $now)");
    aoOk($db, "INSERT INTO devices (id, shop_id, mac, driver, account_id, created_ms) VALUES (1, 1, 'AA:BB:CC:DD:EE:FF', 'fake.plug', 1, $now)");

    return [$db, $now];
}

function aoReading(ConnectionInterface $db, int $ts): void
{
    aoOk($db, "INSERT INTO readings (device_id, ts_ms, shop_id, power_w, relay_on) VALUES (1, $ts, 1, 1.5, 1)");
}

test('readings_cannot_be_updated', function () {
    [$db, $now] = aoFixture($this);
    aoReading($db, $now);
    expect(aoErr($db, 'UPDATE readings SET power_w = 0'))->toContain('append-only');
});

test('young_readings_cannot_be_deleted_even_with_a_summary', function () {
    [$db, $now] = aoFixture($this);
    $ts = $now - $now % 60_000;
    aoReading($db, $ts);
    aoOk($db, "INSERT INTO readings_minute (device_id, minute_ms, shop_id, samples, power_avg_w, power_min_w, power_max_w, energy_wh, relay_off_any) VALUES (1, $ts, 1, 1, 1.5, 1.5, 1.5, 0.0, 0)");
    aoErr($db, 'DELETE FROM readings');
});

test('old_readings_need_a_minute_summary_before_deletion', function () {
    [$db, $now] = aoFixture($this);
    $old = $now - 400 * APPEND_ONLY_DAY_MS;
    $old -= $old % 60_000;
    aoReading($db, $old);
    aoErr($db, 'DELETE FROM readings', 'deleted unsummarised row');
    aoOk($db, "INSERT INTO readings_minute (device_id, minute_ms, shop_id, samples, power_avg_w, power_min_w, power_max_w, energy_wh, relay_off_any) VALUES (1, $old, 1, 1, 1.5, 1.5, 1.5, 0.0, 0)");
    expect(aoOk($db, 'DELETE FROM readings'))->toBe(1);
    aoErr($db, 'DELETE FROM readings_minute');
    aoErr($db, 'UPDATE readings_minute SET samples = 2');
});

test('events_cannot_be_deleted_and_only_open_ones_can_be_closed', function () {
    [$db, $now] = aoFixture($this);
    aoOk($db, "INSERT INTO events (id, shop_id, device_id, kind, cause, started_ms) VALUES (1, 1, 1, 'gap', 'plug_unreachable', $now)");
    aoErr($db, 'DELETE FROM events');
    // other columns of an open event are fixed
    aoErr($db, "UPDATE events SET kind = 'relay_off', cause = NULL");
    aoErr($db, 'UPDATE events SET started_ms = started_ms - 1');
    aoErr($db, 'UPDATE events SET shop_id = 2');
    // closing (with a refined cause and detail) is allowed once
    $close = sprintf("UPDATE events SET ended_ms = %d, cause = 'plug_restarted', detail = 'x' WHERE id = 1", $now + 5000);
    expect(aoOk($db, $close))->toBe(1);
    aoErr($db, "UPDATE events SET detail = 'changed'", 'closed event changed');
    aoErr($db, 'UPDATE events SET ended_ms = ended_ms + 1');
});

test('audit_log_cannot_be_changed_or_forked', function () {
    [$db] = aoFixture($this);
    // setup wrote seq 1
    aoErr($db, "UPDATE audit_log SET data = '{}'");
    aoErr($db, 'DELETE FROM audit_log');
    $badSeq = "INSERT INTO audit_log (seq, ts_ms, entity, entity_id, action, data, prev_hash, hash) VALUES (5, 0, 'shop', 1, 'create', '{}', zeroblob(32), zeroblob(32))";
    aoErr($db, $badSeq, 'gap in seq accepted');
    $badPrev = "INSERT INTO audit_log (seq, ts_ms, entity, entity_id, action, data, prev_hash, hash) VALUES (2, 0, 'shop', 1, 'create', '{}', zeroblob(32), zeroblob(32))";
    aoErr($db, $badPrev, 'wrong prev_hash accepted');
});

test('server_runs_only_heartbeat_changes', function () {
    [$db, $now] = aoFixture($this);
    aoOk($db, "INSERT INTO server_runs (id, started_ms, heartbeat_ms, version) VALUES (100, $now, $now, '0.1.0')");
    expect(aoOk($db, sprintf('UPDATE server_runs SET heartbeat_ms = %d WHERE id = 100', $now + 5000)))->toBe(1);
    aoErr($db, "UPDATE server_runs SET version = 'x' WHERE id = 100");
    aoErr($db, 'UPDATE server_runs SET started_ms = 0 WHERE id = 100');
    aoErr($db, 'DELETE FROM server_runs');
});

test('assignment_history_can_only_be_closed', function () {
    [$db, $now] = aoFixture($this);
    aoOk($db, "INSERT INTO machines (id, shop_id, name, kind) VALUES (1, 1, 'Washer 1', 'washer')");
    aoOk($db, "INSERT INTO machine_devices (id, shop_id, machine_id, device_id, from_ms) VALUES (1, 1, 1, 1, $now)");
    aoErr($db, 'DELETE FROM machine_devices');
    aoErr($db, 'DELETE FROM machines');
    aoErr($db, 'UPDATE machine_devices SET device_id = 2');
    expect(aoOk($db, sprintf('UPDATE machine_devices SET to_ms = %d', $now + 1)))->toBe(1);
    aoErr($db, sprintf('UPDATE machine_devices SET to_ms = %d', $now + 2));
});
