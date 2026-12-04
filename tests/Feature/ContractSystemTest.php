<?php

declare(strict_types=1);

use App\Recorder\StorageWatch;
use Illuminate\Testing\TestResponse;
use Tests\Support\Constants;

use function Amp\delay;

// T030: port of crates/wattlark-server/tests/contract_system.rs (T064): `GET /health`,
// `GET /audit` and `GET /audit/verify`.

const AUDIT_FIELDS = ['action', 'actor_user_id', 'data', 'entity', 'entity_id', 'seq', 'shop_id', 'ts_ms'];

function systemHealth(object $t): TestResponse
{
    return $t->anonymous('GET', '/api/health', Constants::REMOTE_IP);
}

/**
 * Open and closed `storage_low` events: [shop, device_id, ended_ms], by shop.
 *
 * @return list<array{0: int, 1: ?int, 2: ?int}>
 */
function storageLow(): array
{
    $int = fn (mixed $v): ?int => $v === null ? null : (int) $v;

    return array_map(
        fn (object $r): array => [(int) $r->shop_id, $int($r->device_id), $int($r->ended_ms)],
        test()->recStore()->reader()->select("SELECT shop_id, device_id, ended_ms FROM events WHERE kind = 'storage_low' ORDER BY shop_id"),
    );
}

/** Polls (real time, 5 s cap) until `$f` holds, running the event loop meanwhile. */
function systemWaitUntil(callable $f): void
{
    $deadline = hrtime(true) + 5_000_000_000;
    while (! $f()) {
        expect(hrtime(true))->toBeLessThan($deadline, 'timed out');
        delay(0.005);
    }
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

test('health_reports_low_storage_and_one_event_per_shop', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $other = $this->createShop('Second shop');
    $this->runSecs(60);
    $n = $this->scalar('SELECT count(*) FROM readings WHERE ts_ms >= 0');
    expect($n)->toBeGreaterThanOrEqual(55, "$n readings");

    // A minute of readings is measured over the minimum one-hour span.
    $r = systemHealth($this);
    $perDay = $r->json('storage.bytes_per_day');
    expect($perDay)->toBe($n * StorageWatch::READING_BYTES * 24, $r->getContent())
        ->and($r->json('storage.low'))->toBeFalse();

    // Less than 7 days' worth free: low.
    $this->fakeFree->bytes = StorageWatch::LOW_DAYS * $perDay - 1;
    $r = systemHealth($this);
    expect($r->json('storage.low'))->toBeTrue($r->getContent());
    $days = $r->json('storage.days_left');
    expect($days < StorageWatch::LOW_DAYS && $days > StorageWatch::LOW_DAYS - 0.01)->toBeTrue((string) $days);
    expect(storageLow())->toBe([], 'health itself writes nothing');

    // The check (run at startup and hourly) opens one event per shop, device_id NULL.
    $s = StorageWatch::check($this->recStore(), $this->fakeFree, $this->now());
    expect($s->low)->toBeTrue();
    StorageWatch::check($this->recStore(), $this->fakeFree, $this->now());
    expect(storageLow())->toBe([[$f->shop, null, null], [$other, null, null]]);
    $ev = $this->shopEvents($f->shop, 'storage_low');
    expect($ev[0]->detail)->toContain('days of readings left');

    // Space freed: the events close.
    $this->fakeFree->bytes = StorageWatch::LOW_DAYS * $perDay * 2;
    $now = $this->now();
    expect(StorageWatch::check($this->recStore(), $this->fakeFree, $now)->low)->toBeFalse();
    expect(storageLow())->toBe([[$f->shop, null, $now], [$other, null, $now]]);

    // Low again: a new episode.
    $this->fakeFree->bytes = 1;
    StorageWatch::check($this->recStore(), $this->fakeFree, $now + 1);
    expect(storageLow())->toHaveCount(4);
});

test('storage_is_checked_at_startup_and_hourly', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(10);
    $this->fakeFree->bytes = 1;
    $this->restart();
    systemWaitUntil(fn (): bool => count(storageLow()) === 1);

    $this->fakeFree->bytes = 1_000_000_000_000;
    delay(0.05);
    expect(storageLow()[0][2])->toBeNull('not before an hour');
    $this->advance(StorageWatch::STORAGE_CHECK_MS);
    systemWaitUntil(fn (): bool => storageLow()[0][2] !== null);
    expect(storageLow()[0][0])->toBe($f->shop);
});

test('health_when_free_space_cannot_be_read', function () {
    $this->withOwner();
    $this->registerPlug();
    $this->runSecs(5);
    $this->fakeFree->bytes = null;
    $r = systemHealth($this);
    expect($r->status())->toBe(200)
        ->and($r->json('storage.free_bytes'))->toBeNull()
        ->and($r->json('storage.days_left'))->toBeNull()
        ->and($r->json('storage.low'))->toBeFalse()
        ->and($r->json('storage.bytes_per_day'))->toBeGreaterThan(0);
});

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
