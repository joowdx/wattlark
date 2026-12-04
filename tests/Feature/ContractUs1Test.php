<?php

declare(strict_types=1);

use App\Drivers\Fake\FakeDriver;
use Illuminate\Testing\TestResponse;
use Tests\Support\Constants;

use function Amp\async;
use function Amp\delay;

// T028: port of crates/wattlark-server/tests/contract_us1.rs (T029): the shop, machine, account,
// device and scan routes. unscanned_plug_registers_with_null_model_and_open_gap needs the
// recorder harness.

const SHOP_KEYS = ['gap_threshold_s', 'id', 'name', 'time_zone'];
const MACHINE_KEYS = ['active', 'device_id', 'id', 'kind', 'name', 'shop_id'];
const ACCOUNT_KEYS = ['id', 'login', 'password_set_ms', 'shop_id', 'status', 'vendor'];
const DEVICE_KEYS = ['account_id', 'driver', 'enabled', 'id', 'last_ip', 'mac', 'machine_id', 'model', 'shop_id'];
const FOUND_KEYS = ['driver', 'ip', 'mac', 'model', 'registered_device_id'];

/** Runs a write and checks it added exactly one audit entry (or none when it failed). */
function audited(object $t, Closure $call): TestResponse
{
    $before = $t->countRows('audit_log');
    $r = $call();
    $want = $r->isSuccessful() ? 1 : 0;
    expect($t->countRows('audit_log') - $before)->toBe($want, "audit entries for {$r->status()} {$r->getContent()}");

    return $r;
}

test('shops_routes', function () {
    $this->withOwner();
    $r = audited($this, fn () => $this->apiPost('/api/shops', ['name' => 'Main', 'time_zone' => 'Asia/Manila']));
    expect($r->status())->toBe(201)
        ->and($this->keysOf($r->json()))->toBe(SHOP_KEYS)
        ->and($r->json('gap_threshold_s'))->toBe(10);
    $id = $r->json('id');
    // Field order is the Rust struct's.
    expect($r->getContent())->toBe("{\"id\":$id,\"name\":\"Main\",\"time_zone\":\"Asia/Manila\",\"gap_threshold_s\":10}");

    $r = audited($this, fn () => $this->apiPost('/api/shops', ['name' => 'X', 'time_zone' => 'Mars/Base']));
    expect($r->status())->toBe(400)
        ->and($r->json('error'))->toBe('invalid');
    $r = audited($this, fn () => $this->apiPost('/api/shops', ['name' => 'Main', 'time_zone' => 'UTC']));
    expect($r->status())->toBe(409)
        ->and($r->json('error'))->toBe('name_taken');

    $r = $this->apiGet('/api/shops');
    expect($r->status())->toBe(200)
        ->and($r->json())->toHaveCount(1)
        ->and($this->keysOf($r->json(0)))->toBe(SHOP_KEYS);

    $r = audited($this, fn () => $this->apiPatch("/api/shops/$id", ['gap_threshold_s' => 20, 'name' => 'Main St']));
    expect($r->status())->toBe(200, $r->getContent())
        ->and($r->json('gap_threshold_s'))->toBe(20)
        ->and($r->json('name'))->toBe('Main St');
    $r = audited($this, fn () => $this->apiPatch("/api/shops/$id", ['gap_threshold_s' => 4]));
    expect($r->status())->toBe(400);
    $r = audited($this, fn () => $this->apiPatch("/api/shops/$id", ['time_zone' => 'Nowhere']));
    expect($r->status())->toBe(400);
    $this->createShop('Other');
    $r = audited($this, fn () => $this->apiPatch("/api/shops/$id", ['name' => 'Other']));
    expect($r->status())->toBe(409);
    expect($this->apiPatch('/api/shops/9999', ['name' => 'Y'])->status())->toBe(404);
});

test('machines_routes', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $path = "/api/shops/$shop/machines";
    $r = audited($this, fn () => $this->apiPost($path, ['name' => 'Washer 1', 'kind' => 'washer']));
    expect($r->status())->toBe(201)
        ->and($this->keysOf($r->json()))->toBe(MACHINE_KEYS)
        ->and($r->json('active'))->toBeTrue()
        ->and($r->json('device_id'))->toBeNull();
    $id = $r->json('id');

    $r = audited($this, fn () => $this->apiPost($path, ['name' => 'Iron', 'kind' => 'iron']));
    expect($r->status())->toBe(400);
    $r = audited($this, fn () => $this->apiPost($path, ['name' => 'Washer 1', 'kind' => 'dryer']));
    expect($r->status())->toBe(409)
        ->and($r->json('error'))->toBe('name_taken');

    $r = audited($this, fn () => $this->apiPatch("/api/machines/$id", ['active' => false, 'name' => 'W1']));
    expect($r->status())->toBe(200)
        ->and($r->json('active'))->toBeFalse()
        ->and($r->json('name'))->toBe('W1');

    $r = $this->apiGet($path);
    expect($r->status())->toBe(200)
        ->and($this->keysOf($r->json(0)))->toBe(MACHINE_KEYS)
        ->and($this->apiGet('/api/shops/9999/machines')->status())->toBe(404);
});

test('machine_device_assignment', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $other = $this->createMachine($f->shop, 'Washer 2');
    $dev = $f->device;

    // Already on Washer 1.
    $r = audited($this, fn () => $this->apiPut("/api/machines/$other/device", ['device_id' => $dev]));
    expect($r->status())->toBe(409)
        ->and($r->json('error'))->toBe('device_assigned_elsewhere');

    // Unassign, then assign to Washer 2.
    $r = audited($this, fn () => $this->apiPut("/api/machines/{$f->machine}/device", ['device_id' => null]));
    expect($r->status())->toBe(200)
        ->and($this->keysOf($r->json()))->toBe(MACHINE_KEYS)
        ->and($r->json('device_id'))->toBeNull();
    $r = audited($this, fn () => $this->apiPut("/api/machines/$other/device", ['device_id' => $dev]));
    expect($r->status())->toBe(200)
        ->and($r->json('device_id'))->toBe($dev);

    // A device from another shop.
    $shop2 = $this->createShop('Second');
    $m2 = $this->createMachine($shop2, 'Washer 1');
    $r = audited($this, fn () => $this->apiPut("/api/machines/$m2/device", ['device_id' => $dev]));
    expect($r->status())->toBe(400)
        ->and($this->apiPut('/api/machines/9999/device', ['device_id' => $dev])->status())->toBe(404);
});

test('accounts_routes', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $path = "/api/shops/$shop/accounts";
    $body = ['vendor' => 'tplink', 'login' => Constants::TAPO_LOGIN, 'password' => Constants::TAPO_PASSWORD];
    $r = audited($this, fn () => $this->apiPost($path, $body));
    expect($r->status())->toBe(201, $r->getContent())
        ->and($this->keysOf($r->json()))->toBe(ACCOUNT_KEYS)
        ->and($r->json('status'))->toBe('ok');
    $id = $r->json('id');
    $setMs = $r->json('password_set_ms');

    $r = audited($this, fn () => $this->apiPost($path, $body));
    expect($r->status())->toBe(409)
        ->and($r->json('error'))->toBe('login_taken');
    $r = audited($this, fn () => $this->apiPost($path, ['vendor' => 'acme', 'login' => 'a', 'password' => 'b']));
    expect($r->status())->toBe(400);

    $r = $this->apiGet($path);
    expect($r->status())->toBe(200)
        ->and($this->keysOf($r->json(0)))->toBe(ACCOUNT_KEYS);

    $this->clock()->advance(5000);
    $r = audited($this, fn () => $this->apiPut("/api/accounts/$id/password", ['password' => 'new-one']));
    expect($r->status())->toBe(200)
        ->and($this->keysOf($r->json()))->toBe(ACCOUNT_KEYS)
        ->and($r->json('password_set_ms'))->toBeGreaterThan($setMs);
    expect($this->apiPut('/api/accounts/9999/password', ['password' => 'x'])->status())->toBe(404);
    // Audit data never carries the password.
    $data = DB::table('audit_log')->where('entity', 'account')->pluck('data')->all();
    expect($data)->not->toBeEmpty();
    foreach ($data as $d) {
        expect($d)->toContain('<set>')
            ->not->toContain('new-one')
            ->not->toContain(Constants::TAPO_PASSWORD);
    }
});

test('scan_and_devices_routes', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $account = $this->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    $machine = $this->createMachine($shop, 'Washer 1');
    $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);

    $r = $this->scan($shop, $account);
    expect($r->status())->toBe(200, $r->getContent());
    $found = $r->json();
    expect($found)->toHaveCount(1)
        ->and($this->keysOf($found[0]))->toBe(FOUND_KEYS)
        ->and($found[0]['driver'])->toBe(FakeDriver::DRIVER)
        ->and($found[0]['registered_device_id'])->toBeNull()
        ->and($found[0]['ip'])->toBe(Constants::PLUG_IP);

    $r = audited($this, fn () => $this->register($shop, $account, Constants::PLUG_MAC, $machine));
    expect($r->status())->toBe(201, $r->getContent())
        ->and($this->keysOf($r->json()))->toBe(DEVICE_KEYS)
        ->and($r->json('model'))->toBe('P110M')
        ->and($r->json('last_ip'))->toBe(Constants::PLUG_IP)
        ->and($r->json('machine_id'))->toBe($machine)
        ->and($r->json('enabled'))->toBeTrue();
    $dev = $r->json('id');

    expect($this->scan($shop, $account)->json('0.registered_device_id'))->toBe($dev);
    $r = $this->apiGet("/api/shops/$shop/devices");
    expect($r->status())->toBe(200)
        ->and($this->keysOf($r->json(0)))->toBe(DEVICE_KEYS);

    // Errors.
    $r = audited($this, fn () => $this->register($shop, $account, Constants::PLUG_MAC, null));
    expect([$r->status(), $r->json('error')])->toBe([409, 'mac_taken']);
    $r = audited($this, fn () => $this->apiPost("/api/shops/$shop/devices", ['mac' => 'AA:BB:CC:00:00:09', 'driver' => 'acme.meter', 'account_id' => $account]));
    expect($r->status())->toBe(422)
        ->and($r->json('error'))->toBe('unsupported_driver');
    $shop2 = $this->createShop('Second');
    $r = audited($this, fn () => $this->register($shop2, $account, 'AA:BB:CC:00:00:0A', null));
    expect($r->status())->toBe(400)
        ->and($r->json('fields.account_id'))->toBeString();
    $r = $this->apiPost("/api/shops/$shop/devices", ['mac' => 'nope', 'driver' => 'x', 'account_id' => $account]);
    expect($r->status())->toBe(400);
});

test('scan_can_target_one_plug_ip', function () {
    // research.md R4: a plug on another subnet is only reached by unicast discovery.
    $this->withOwner();
    $shop = $this->createShop('Main');
    $account = $this->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);
    $this->addPlug('192.168.1.51', 'AA:BB:CC:DD:EE:02');
    $path = "/api/shops/$shop/scan";

    $r = $this->apiPost($path, ['account_id' => $account]);
    expect($r->json())->toHaveCount(2, $r->getContent());
    $r = $this->apiPost($path, ['account_id' => $account, 'target' => Constants::PLUG_IP]);
    expect($r->status())->toBe(200, $r->getContent());
    $found = $r->json();
    expect($found)->toHaveCount(1, $r->getContent())
        ->and($found[0]['ip'])->toBe(Constants::PLUG_IP)
        ->and($found[0]['mac'])->toBe(Constants::PLUG_MAC);
    $r = $this->apiPost($path, ['account_id' => $account, 'target' => '192.168.1.99']);
    expect($r->json())->toBe([], $r->getContent());
    foreach (['plug.local', '192.168.1.300', ''] as $bad) {
        $r = $this->apiPost($path, ['account_id' => $account, 'target' => $bad]);
        expect($r->status())->toBe(400, "$bad: {$r->getContent()}")
            ->and($r->json('fields.target'))->toBeString();
    }
});

test('one_scan_at_a_time_per_shop', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $account = $this->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    $this->lan()->holdScans(true);
    // The first scan runs in a fiber and stops inside discovery, holding the shop's scan lock.
    $first = async(fn () => $this->scan($shop, $account));
    $deadline = microtime(true) + 5;
    while ($this->lan()->scansHeld() === 0 && microtime(true) < $deadline) {
        delay(0);
    }
    $second = $this->scan($shop, $account);
    $this->lan()->holdScans(false);
    $first = $first->await();
    expect($first->status())->toBe(200, $first->getContent())
        ->and($second->status())->toBe(409)
        ->and($second->json('error'))->toBe('scan_running');
    // The lock is released afterwards.
    expect($this->scan($shop, $account)->status())->toBe(200);
});

test('unscanned_plug_registers_with_null_model_and_open_gap', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $account = $this->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    $r = audited($this, fn () => $this->register($shop, $account, Constants::PLUG_MAC, null));
    expect($r->status())->toBe(201, $r->getContent())
        ->and($r->json('model'))->toBeNull()
        ->and($r->json('last_ip'))->toBeNull();
    $dev = $r->json('id');
    $this->settle();
    $this->runSecs(12);
    $open = $this->scalar("SELECT count(*) FROM events WHERE device_id = $dev AND kind = 'gap' AND ended_ms IS NULL");
    expect($open)->toBe(1)
        ->and($this->countRows('readings'))->toBe(0);
});

test('scan_refused_password_is_422', function () {
    // 005 research R13: plugs answered but all refused the password → 422, not an empty list.
    $this->withOwner();
    $shop = $this->createShop('Main');
    $account = $this->createAccount($shop, Constants::TAPO_LOGIN, 'not-the-plug-password');
    $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);
    $r = $this->scan($shop, $account);
    expect($r->status())->toBe(422, $r->getContent())
        ->and($r->json('error'))->toBe('password_refused')
        ->and($r->getContent())->not->toContain('not-the-plug-password');

    // Nothing answering at all is still an empty result.
    $r = $this->apiPost("/api/shops/$shop/scan", ['account_id' => $account, 'target' => '192.168.1.99']);
    expect($r->status())->toBe(200, $r->getContent())
        ->and($r->json())->toBe([]);
});
