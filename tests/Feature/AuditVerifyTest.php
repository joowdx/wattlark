<?php

declare(strict_types=1);

use App\Secrets\MasterKey;
use App\Secrets\Sealer;
use App\Secrets\Secret;
use App\Store\Accounts;
use App\Store\Audit;
use App\Store\AuditWrite;
use App\Store\Machines;
use App\Store\Shops;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Support\Facades\File;
use Tests\Support\StoreHelpers;

// T016: port of crates/wattlark-server/tests/audit_verify.rs (SC-008). Any change to a stored
// audit entry is caught by verification, which names the first bad entry. Until the HTTP API
// existed the history was written through the store the way the handlers write it, and
// `GET /api/audit/verify` is `App\Store\Audit::verify`; the last test goes through the API.

pest()->use(StoreHelpers::class);

/** An owner, a shop, an account and two machines: at least five audit entries. */
function withHistory(object $t): array
{
    $store = $t->openStore();
    $now = $t->nowMs();
    $owner = $t->setupOwnerInStore($store, $now);
    $sealer = new Sealer(MasterKey::fromBytes(random_bytes(32)));

    $shop = $store->transaction(function (ConnectionInterface $db) use ($now, $owner): int {
        $shop = Shops::create($db, 'Shop', 'UTC', $now);
        Audit::append($db, $now, new AuditWrite($owner, $shop->id, 'shop', $shop->id, 'create',
            (object) ['name' => $shop->name, 'time_zone' => $shop->timeZone]));

        return $shop->id;
    });
    $store->transaction(function (ConnectionInterface $db) use ($now, $owner, $shop, $sealer): void {
        $a = Accounts::create($db, $sealer, $shop, 'tplink', 'tapo@example.com', new Secret('vendor-pw-123'), $now);
        Audit::append($db, $now, new AuditWrite($owner, $shop, 'account', $a->id, 'create',
            (object) ['vendor' => $a->vendor, 'login' => $a->login, 'password' => '<set>']));
    });
    foreach (['Washer 1', 'Washer 2'] as $name) {
        $store->transaction(function (ConnectionInterface $db) use ($now, $owner, $shop, $name): void {
            $m = Machines::create($db, $shop, $name, 'washer');
            Audit::append($db, $now, new AuditWrite($owner, $shop, 'machine', $m->id, 'create',
                (object) ['name' => $m->name, 'kind' => $m->kind]));
        });
    }

    expect((int) $store->reader()->scalar('SELECT count(*) FROM audit_log'))->toBeGreaterThanOrEqual(5)
        ->and(Audit::verify($store->reader())->ok)->toBeTrue();

    return [$store, $shop];
}

/** Runs `$sql` with the audit triggers dropped, as someone with raw file access could. */
function tamper(Store $store, string $sql): void
{
    $w = $store->writer();
    foreach (['audit_log_no_update', 'audit_log_no_delete', 'audit_log_chain'] as $trigger) {
        $w->statement("DROP TRIGGER IF EXISTS $trigger");
    }
    $w->statement($sql);
}

function brokenAt(Store $store): int
{
    $v = Audit::verify($store->reader());
    expect($v->ok)->toBeFalse();

    return $v->firstBadSeq;
}

test('sc008_edited_data_is_caught', function () {
    [$store] = withHistory($this);
    tamper($store, 'UPDATE audit_log SET data = \'{"name":"Forged"}\' WHERE seq = 3');
    expect(brokenAt($store))->toBe(3);
});

test('sc008_edited_actor_or_time_is_caught', function () {
    [$store] = withHistory($this);
    tamper($store, 'UPDATE audit_log SET actor_user_id = NULL WHERE seq = 4');
    expect(brokenAt($store))->toBe(4);

    // A second fresh server: a new data directory.
    $store->close();
    File::deleteDirectory($this->dataDir);
    $this->dataDir = sys_get_temp_dir().'/wattlark-test-'.bin2hex(random_bytes(6));
    $this->refreshApplication();
    [$store] = withHistory($this);
    tamper($store, 'UPDATE audit_log SET ts_ms = ts_ms - 86400000 WHERE seq = 2');
    expect(brokenAt($store))->toBe(2);
});

test('sc008_deleted_entry_is_caught', function () {
    [$store] = withHistory($this);
    tamper($store, 'DELETE FROM audit_log WHERE seq = 3');
    expect(brokenAt($store))->toBe(3);
});

test('sc008_swapped_entries_are_caught', function () {
    [$store] = withHistory($this);
    tamper($store, 'UPDATE audit_log SET data = CASE seq
             WHEN 2 THEN (SELECT data FROM audit_log WHERE seq = 3)
             ELSE (SELECT data FROM audit_log WHERE seq = 2) END
         WHERE seq IN (2, 3)');
    expect(brokenAt($store))->toBe(2);
});

test('sc008_forged_hash_is_caught', function () {
    [$store] = withHistory($this);
    tamper($store, 'UPDATE audit_log SET hash = zeroblob(32) WHERE seq = 2');
    expect(brokenAt($store))->toBe(2);
});

/** with_history through the API (audit_verify.rs `with_history`). */
function withApiHistory(object $t): int
{
    $t->withOwner();
    $shop = $t->createShop('Shop');
    $t->createAccount($shop, 'tapo@example.com', 'vendor-pw-123');
    $t->createMachine($shop, 'Washer 1');
    $t->createMachine($shop, 'Washer 2');
    expect($t->countRows('audit_log'))->toBeGreaterThanOrEqual(5)
        ->and($t->apiGet('/api/audit/verify')->json('ok'))->toBeTrue();

    return $shop;
}

function writeRefused(object $t): void
{
    $r = $t->apiPost('/api/shops', ['name' => 'Another', 'time_zone' => 'UTC']);
    expect($r->status())->toBe(503, $r->getContent())
        ->and($r->json('error'))->toBe('audit_broken');
}

test('broken_chain_refuses_writes_now_and_after_restart', function () {
    $shop = withApiHistory($this);
    tamper(app(Store::class), 'UPDATE audit_log SET entity_id = 999 WHERE seq = 2');
    $before = $this->countRows('audit_log');

    // The verify request itself turns writes off.
    $r = $this->apiGet('/api/audit/verify');
    expect($r->status())->toBe(200, $r->getContent())
        ->and($r->json('ok'))->toBeFalse()
        ->and($r->json('first_bad_seq'))->toBe(2);
    writeRefused($this);
    $r = $this->apiPost("/api/shops/$shop/machines", ['name' => 'Dryer', 'kind' => 'dryer']);
    expect($r->status())->toBe(503, $r->getContent())
        ->and($this->apiGet('/api/health')->json('audit_ok'))->toBeFalse();

    // So does startup: the restarted app has no cached result and verifies again.
    $this->restartApp();
    $this->bindFakes();
    expect($this->apiGet('/api/health')->json('audit_ok'))->toBeFalse();
    writeRefused($this);
    // Reads still work.
    expect($this->apiGet('/api/audit')->status())->toBe(200)
        ->and($this->countRows('audit_log'))->toBe($before);
});
