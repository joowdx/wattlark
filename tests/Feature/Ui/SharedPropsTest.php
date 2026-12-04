<?php

declare(strict_types=1);

// T073: the shared props of contracts/ui-pages.md on every page.

use App\Actions\StorageEstimate;
use App\Actions\VerifyAudit;
use App\Store\Store;
use App\Support\Labels;
use Illuminate\Support\Facades\Cache;
use Tests\Support\Constants;

beforeEach(function () {
    $this->probeRoutes();
    $this->withOwner();
});

test('every_page_gets_owner_shops_current_shop_and_the_rest', function () {
    $a = $this->createShop('Main');
    $b = $this->createShop('Second');
    $props = $this->pageOf($this->web('GET', "/_probe/shops/$b/page"))['props'];

    expect(array_keys($props))->toEqualCanonicalizing(['owner', 'shops', 'currentShop', 'banners', 'flash', 'errors', 'labels', 'status', 'message'])
        ->and($props['owner'])->toBe(['id' => $this->ownerId(), 'login' => Constants::OWNER_LOGIN])
        ->and($props['shops'])->toBe([
            ['id' => $a, 'name' => 'Main', 'time_zone' => 'Asia/Manila'],
            ['id' => $b, 'name' => 'Second', 'time_zone' => 'Asia/Manila'],
        ])
        ->and($props['currentShop'])->toBe(['id' => $b, 'name' => 'Second', 'time_zone' => 'Asia/Manila', 'gap_threshold_s' => 10])
        ->and($props['banners'])->toBe([])
        ->and($props['flash'])->toBe(['success' => null, 'error' => null])
        ->and($props['errors'])->toBe([])
        ->and($props['labels'])->toBe(Labels::shared());
});

test('without_a_shop_in_the_route_the_last_shop_opened_is_current', function () {
    $a = $this->createShop('Main');
    $b = $this->createShop('Second');

    // Nothing opened yet: the first shop.
    expect($this->pageOf($this->web('GET', '/_probe/page'))['props']['currentShop']['id'])->toBe($a);

    $this->web('GET', "/_probe/shops/$b/page")->assertOk();
    expect($this->pageOf($this->web('GET', '/_probe/page'))['props']['currentShop']['id'])->toBe($b);
});

test('no_shop_at_all_is_null', function () {
    $props = $this->pageOf($this->web('GET', '/_probe/page'))['props'];

    expect($props['shops'])->toBe([])
        ->and($props['currentShop'])->toBeNull();
});

test('a_shop_that_does_not_exist_is_the_404_error_page', function () {
    $r = $this->web('GET', '/_probe/shops/999/page');
    $r->assertNotFound();

    expect($this->pageOf($r)['component'])->toBe('Error')
        ->and($this->pageOf($r)['props']['status'])->toBe(404);
});

test('labels_are_sent_once_and_kept_by_the_client', function () {
    $page = $this->pageOf($this->web('GET', '/_probe/page', inertia: true));

    expect($page['onceProps'] ?? null)->toHaveKey('labels')
        ->and($page['props']['labels']['causes']['auth_failed'])->toBe('Plug refused the account password');

    // A later visit that already holds them is not sent them again.
    $again = $this->web('GET', '/_probe/page', [], ['X-Inertia-Except-Once-Props' => 'labels'], inertia: true);
    expect($again->json('props'))->not->toHaveKey('labels');
});

test('banner_the_change_history_failed_verification', function () {
    Cache::put(VerifyAudit::CACHE_KEY, false);
    $banners = $this->pageOf($this->web('GET', '/_probe/page'))['props']['banners'];

    expect($banners)->toBe([[
        'kind' => 'audit_broken',
        'text' => 'The change history failed verification, so changes are refused.',
        'href' => '/system',
    ]]);
});

test('banner_storage_running_low_with_the_days_left', function () {
    $f = $this->registerPlug();
    $db = $this->app->make(Store::class)->writer();
    for ($i = 1; $i <= 120; $i++) {
        $db->insert('INSERT INTO readings (device_id, ts_ms, shop_id, power_w, relay_on) VALUES (?, ?, ?, 1.5, 1)', [$f->device, $this->now() - $i * 1000, $f->shop]);
    }
    $perDay = StorageEstimate::estimate($db, $this->fakeFree, $this->now())['bytes_per_day'];
    expect($perDay)->toBeGreaterThan(0);
    $this->fakeFree->bytes = (int) (3.5 * $perDay);

    $banners = $this->pageOf($this->web('GET', '/_probe/page'))['props']['banners'];
    expect($banners)->toBe([[
        'kind' => 'storage_low',
        'text' => 'Storage is running low: about 3 days of readings still fit on the disk.',
        'href' => '/system',
    ]]);

    // Free space that cannot be read: no estimate, no banner (as /api/health).
    $this->fakeFree->bytes = null;
    expect($this->pageOf($this->web('GET', '/_probe/page'))['props']['banners'])->toBe([]);
});

test('banner_an_account_whose_password_the_plugs_refused', function () {
    $shop = $this->createShop('Main');
    $other = $this->createShop('Second');
    $acc = $this->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    $this->createAccount($other, 'other@example.com', Constants::TAPO_PASSWORD);
    $this->app->make(Store::class)->writer()->update("UPDATE vendor_accounts SET status = 'needs_password'");

    $banners = $this->pageOf($this->web('GET', "/_probe/shops/$shop/page"))['props']['banners'];
    expect($banners)->toBe([[
        'kind' => 'needs_password',
        'text' => 'The plugs refused the password of account '.Constants::TAPO_LOGIN.', so its plugs are not recording.',
        'href' => "/shops/$shop/accounts#account-$acc",
    ]]);
    expect(json_encode($banners))->not->toContain(Constants::TAPO_PASSWORD);
});
