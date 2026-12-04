<?php

declare(strict_types=1);

use Illuminate\Testing\TestResponse;
use Tests\Support\Constants;

// T030: port of crates/wattlark-server/tests/contract_system.rs (T064): `GET /health`,
// `GET /audit` and `GET /audit/verify`. The tests that need readings from the recorder or the
// storage check (health_reports_low_storage_and_one_event_per_shop,
// storage_is_checked_at_startup_and_hourly, health_when_free_space_cannot_be_read) wait for the
// recorder harness.

const AUDIT_FIELDS = ['action', 'actor_user_id', 'data', 'entity', 'entity_id', 'seq', 'shop_id', 'ts_ms'];

function systemHealth(object $t): TestResponse
{
    return $t->anonymous('GET', '/api/health', Constants::REMOTE_IP);
}

/** @return list<int> */
function auditSeqs(object $t, string $query): array
{
    $r = $t->apiGet("/api/audit$query");
    expect($r->status())->toBe(200, $r->getContent());

    return array_map(fn (array $e): int => $e['seq'], $r->json());
}

test('health_needs_no_auth_and_has_only_its_fields', function () {
    $this->withOwner();
    $shop = $this->createShop('Secret Street Laundry');
    $r = systemHealth($this);
    expect($r->status())->toBe(200, $r->getContent())
        ->and($this->keysOf($r->json()))->toBe(['audit_ok', 'ok', 'storage'])
        ->and($r->json('ok'))->toBeTrue()
        ->and($r->json('audit_ok'))->toBeTrue()
        ->and($this->keysOf($r->json('storage')))->toBe(['bytes_per_day', 'days_left', 'free_bytes', 'low'])
        ->and($r->json('storage.free_bytes'))->toBe(1_000_000_000_000)
        ->and($r->json('storage.bytes_per_day'))->toBe(0)
        ->and($r->json('storage.days_left'))->toBeNull()
        ->and($r->json('storage.low'))->toBeFalse()
        ->and($r->getContent())->not->toContain('Secret Street')
        ->and($r->getContent())->not->toContain("\"$shop\"");
    // serde_json::json! sorts keys.
    expect($r->getContent())->toBe('{"audit_ok":true,"ok":true,"storage":{"bytes_per_day":0,"days_left":null,"free_bytes":1000000000000,"low":false}}');

    // Works before setup too.
    $this->sessionCookie = null;
    File::deleteDirectory($this->dataDir);
    $this->dataDir = sys_get_temp_dir().'/wattlark-test-'.bin2hex(random_bytes(6));
    $this->refreshApplication();
    $this->bindFakes();
    expect(systemHealth($this)->status())->toBe(200)
        ->and($this->countRows('users'))->toBe(0);
});

test('health_reports_low_storage_and_one_event_per_shop')->todo('needs the recorder harness (run_secs, retention::check)');

test('storage_is_checked_at_startup_and_hourly')->todo('needs the recorder harness (run_secs, restart, hourly storage check)');

test('health_when_free_space_cannot_be_read')->todo('needs the recorder harness (run_secs for bytes_per_day > 0)');

test('audit_lists_newest_first_with_limit_and_before_seq', function () {
    $this->withOwner();
    $shop = $this->createShop('Shop');
    $this->createAccount($shop, 'tapo@example.com', 'vendor-secret-pw');
    $this->createMachine($shop, 'Washer 1');
    $this->createMachine($shop, 'Washer 2');
    $n = $this->countRows('audit_log');
    expect($n)->toBeGreaterThanOrEqual(4);

    $r = $this->apiGet('/api/audit');
    expect($r->status())->toBe(200, $r->getContent());
    $all = $r->json();
    expect($all)->toHaveCount($n);
    foreach ($all as $e) {
        expect($this->keysOf($e))->toBe(AUDIT_FIELDS);
    }
    expect($r->getContent())->not->toContain('vendor-secret-pw')
        ->and(auditSeqs($this, ''))->toBe(range($n, 1))
        ->and($all[0]['entity'])->toBe('machine')
        ->and($all[0]['action'])->toBe('create')
        ->and($all[0]['shop_id'])->toBe($shop)
        ->and($all[0]['actor_user_id'])->toBe($this->ownerId());

    expect(auditSeqs($this, '?limit=2'))->toBe([$n, $n - 1])
        ->and(auditSeqs($this, "?limit=2&before_seq=$n"))->toBe([$n - 1, $n - 2])
        ->and(auditSeqs($this, '?before_seq=1'))->toBe([]);
    foreach (['?limit=0', '?limit=501', '?limit=x', '?before_seq=x'] as $bad) {
        $r = $this->apiGet("/api/audit$bad");
        expect($r->status())->toBe(400, "$bad: {$r->getContent()}")
            ->and($r->json('error'))->toBe('invalid');
    }
});

test('audit_verify_on_an_intact_chain', function () {
    $this->withOwner();
    $shop = $this->createShop('Shop');
    $this->createMachine($shop, 'Washer 1');
    $r = $this->apiGet('/api/audit/verify');
    expect($r->status())->toBe(200, $r->getContent())
        ->and($this->keysOf($r->json()))->toBe(['entries', 'ok'])
        ->and($r->json('ok'))->toBeTrue()
        ->and($r->json('entries'))->toBe($this->countRows('audit_log'));
});

test('audit_endpoints_need_the_owner', function () {
    $this->withOwner();
    foreach (['/api/audit', '/api/audit/verify'] as $path) {
        expect($this->anonymous('GET', $path)->status())->toBe(401, $path);
    }
    // There is no way to change or remove an entry.
    foreach (['POST', 'PUT', 'PATCH', 'DELETE'] as $m) {
        $r = $this->api($m, '/api/audit');
        expect($r->status())->toBe(405, $m)
            ->and($r->json('error'))->toBe('method_not_allowed');
    }
});
