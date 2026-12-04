<?php

declare(strict_types=1);

// T079: crates/wattlark-server/tests/ui_us1_setup.rs on the Inertia screens. A refused form is a
// 303 back with `errors` (and `_code`), where the 005 page re-rendered with 400 or 409.

use Tests\Support\Constants;

test('as1_1_setup_on_loopback_creates_owner_and_signs_in', function () {
    expect($this->pathOf($this->web('GET', '/')->assertStatus(303)))->toBe('/setup')
        ->and($this->pathOf($this->web('GET', '/login')->assertStatus(303)))->toBe('/setup');

    $page = $this->open('/setup');
    expect($page['component'])->toBe('Setup')
        ->and($page['props']['loopback'])->toBeTrue();

    $this->web('GET', '/setup');
    $r = $this->web('POST', '/setup', [
        'login' => Constants::OWNER_LOGIN,
        'password' => Constants::OWNER_PASSWORD,
        'password_confirmation' => 'something-else-1',
    ]);
    $page = $this->follow($r);
    expect($page['component'])->toBe('Setup')
        ->and($page['props']['errors'])->toHaveKey('password_confirmation')
        ->and($page['props']['errors']['_code'])->toBe('invalid')
        ->and(json_encode($page))->not->toContain(Constants::OWNER_PASSWORD)
        ->and($this->countRows('users'))->toBe(0);

    $r = $this->web('POST', '/setup', [
        'login' => Constants::OWNER_LOGIN,
        'password' => Constants::OWNER_PASSWORD,
        'password_confirmation' => Constants::OWNER_PASSWORD,
    ])->assertStatus(303);
    expect($this->pathOf($r))->toBe('/shops/new')
        ->and($this->sessionCookie)->not->toBeNull();
    $page = $this->follow($r);
    expect($page['component'])->toBe('Shops/Create')
        ->and($page['props']['owner']['login'])->toBe(Constants::OWNER_LOGIN);
    // Setup is done: the setup page now sends to sign-in.
    expect($this->pathOf($this->web('GET', '/setup')->assertStatus(303)))->toBe('/login');
});


test('as1_2_setup_from_lan_shows_explanation_no_form', function () {
    $page = $this->open('/setup', from: Constants::REMOTE_IP);
    expect($page['component'])->toBe('Setup')
        ->and($page['props']['loopback'])->toBeFalse();

    // A hand-made post is refused.
    $this->web('GET', '/setup', from: Constants::REMOTE_IP);
    $r = $this->web('POST', '/setup', [
        'login' => Constants::OWNER_LOGIN,
        'password' => Constants::OWNER_PASSWORD,
        'password_confirmation' => Constants::OWNER_PASSWORD,
    ], from: Constants::REMOTE_IP)->assertStatus(303);
    $page = $this->pageOf($this->web('GET', (string) $r->headers->get('Location'), inertia: true, from: Constants::REMOTE_IP));
    expect($page['props']['errors']['_code'])->toBe('not_local')
        ->and($page['props']['errors']['_form'])->toBe('Setup must be done on the server machine.')
        ->and($this->countRows('users'))->toBe(0)
        ->and($this->sessionCookie)->toBeNull();
});

test('as1_3_add_shop_with_zone_becomes_current', function () {
    $this->withOwner();
    expect($this->pathOf($this->web('GET', '/')->assertStatus(303)))->toBe('/shops/new');
    $page = $this->open('/shops/new');
    expect($page['component'])->toBe('Shops/Create')
        ->and($page['props']['time_zones'])->toContain('Asia/Manila', 'UTC');

    $r = $this->web('POST', '/shops', ['name' => 'Main', 'time_zone' => 'Mars/Base']);
    expect(session()->getOldInput('name'))->toBe('Main');
    $page = $this->follow($r);
    expect($page['component'])->toBe('Shops/Create')
        ->and($page['props']['errors'])->toHaveKey('time_zone');

    $r = $this->web('POST', '/shops', ['name' => 'Main', 'time_zone' => 'Asia/Manila'])->assertStatus(303);
    $to = $this->pathOf($r);
    expect($to)->toMatch('#^/shops/\d+/status$#')
        ->and($this->pathOf($this->web('GET', '/')->assertStatus(303)))->toBe($to);
    // The new shop is the current one on its status page.
    $page = $this->follow($r);
    expect($page['component'])->toBe('Status')
        ->and($page['props']['currentShop']['name'])->toBe('Main')
        ->and($page['props']['currentShop']['time_zone'])->toBe('Asia/Manila');
});
