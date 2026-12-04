<?php

declare(strict_types=1);

// T092: 006 US2-AS2 and FR-003. A bookmark to any 005 screen opens the screen that now does that
// job (after sign-in when needed), and the 005 form targets that changed method still work for a
// tab left open across the upgrade (contracts/ui-pages.md "Old addresses").

use App\Store\Store;
use Tests\Support\Constants;

/** Every 005 GET address that needs a session, with the component that now answers it. */
function oldScreens(int $shop): array
{
    return [
        '/shops/new' => 'Shops/Create',
        "/shops/{$shop}/status" => 'Status',
        "/shops/{$shop}/machines" => 'Machines',
        "/shops/{$shop}/accounts" => 'Accounts',
        "/shops/{$shop}/settings" => 'Shops/Settings',
        "/shops/{$shop}/plugs" => 'Plugs',
        "/shops/{$shop}/events" => 'Events',
        "/shops/{$shop}/events?kind=gap&before_id=9" => 'Events',
        '/system' => 'System',
        '/system?before_seq=5' => 'System',
    ];
}

test('f006_us2_as2_every_005_screen_opens_after_sign_in', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');

    foreach (oldScreens($shop) as $path => $component) {
        // Signed out: the bookmark goes through sign-in and lands where it pointed.
        $this->sessionCookie = null;
        $r = $this->web('GET', $path)->assertStatus(303);
        expect($this->pathOf($r))->toStartWith('/login?next=', $path);
        $next = $this->open($this->pathOf($r))['props']['next'];
        expect($next)->toBe($path);
        $r = $this->web('POST', '/login', ['login' => Constants::OWNER_LOGIN, 'password' => Constants::OWNER_PASSWORD, 'next' => $next]);
        expect($this->pathOf($r))->toBe($path);

        $page = $this->open($path);
        expect($page['component'])->toBe($component, $path);
    }
});

test('f006_us2_as2_root_login_and_setup_still_answer', function () {
    $this->setupOwner();
    $this->sessionCookie = null;
    // `/` without a session goes to sign-in; `/setup` once an owner exists goes there too.
    expect($this->pathOf($this->web('GET', '/')->assertStatus(303)))->toStartWith('/login');
    expect($this->open('/login')['component'])->toBe('Login');
    expect($this->pathOf($this->web('GET', '/setup')->assertStatus(303)))->toBe('/login');

    $this->web('POST', '/login', ['login' => Constants::OWNER_LOGIN, 'password' => Constants::OWNER_PASSWORD])->assertStatus(303);
    expect($this->pathOf($this->web('GET', '/')->assertStatus(303)))->toBe('/shops/new');
    $shop = $this->createShop('Main');
    expect($this->pathOf($this->web('GET', '/')->assertStatus(303)))->toBe("/shops/{$shop}/status");
});

test('f006_us2_as2_old_post_targets_still_work', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $db = fn () => app(Store::class)->reader();
    $this->open("/shops/{$f->shop}/settings");

    // POST /shops/{id}/settings, now PATCH /shops/{shop}.
    $r = $this->web('POST', "/shops/{$f->shop}/settings", ['name' => 'Corner', 'time_zone' => 'Asia/Manila', 'gap_threshold_s' => '45']);
    expect($this->pathOf($r->assertStatus(303)))->toBe("/shops/{$f->shop}/settings");
    $shop = $db()->selectOne('SELECT name, gap_threshold_s FROM shops WHERE id = ?', [$f->shop]);
    expect($shop->name)->toBe('Corner')
        ->and((int) $shop->gap_threshold_s)->toBe(45);

    // POST /machines/{id}, now PATCH /machines/{id}.
    $this->web('POST', "/machines/{$f->machine}", ['name' => 'Washer A'])->assertStatus(303);
    expect($db()->scalar('SELECT name FROM machines WHERE id = ?', [$f->machine]))->toBe('Washer A');

    // POST /machines/{id}/plug, now PUT /machines/{id}/plug: take the plug off.
    $this->web('POST', "/machines/{$f->machine}/plug", ['device_id' => ''])->assertStatus(303);
    expect($db()->scalar('SELECT machine_id FROM machine_devices WHERE device_id = ? AND to_ms IS NULL', [$f->device]))->toBeNull();

    // POST /accounts/{id}/password, now PUT /accounts/{id}/password.
    $before = $this->countRows('audit_log');
    $r = $this->web('POST', "/accounts/{$f->account}/password", ['password' => Constants::TAPO_PASSWORD]);
    expect($this->pathOf($r->assertStatus(303)))->toBe("/shops/{$f->shop}/accounts")
        ->and($this->countRows('audit_log'))->toBe($before + 1);

    // POST /shops/{id}/scan answers on the scan results page.
    $r = $this->web('POST', "/shops/{$f->shop}/scan", ['account_id' => (string) $f->account, 'target' => Constants::PLUG_IP]);
    expect($this->pathOf($r->assertStatus(303)))->toBe("/shops/{$f->shop}/plugs/scan");
    expect($this->open("/shops/{$f->shop}/plugs/scan")['component'])->toBe('Scan');
});

test('f006_us2_as2_old_asset_addresses_are_gone', function () {
    $this->withOwner();
    foreach (['/assets/ui.0123abcd.css', '/assets/ui.0123abcd.js'] as $path) {
        $this->web('GET', $path)->assertNotFound();
    }
});
