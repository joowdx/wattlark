<?php

declare(strict_types=1);

// T091: crates/wattlark-server/tests/ui_us6_session.rs on the Inertia screens.

use Tests\Support\Constants;

test('as6_1_protected_page_redirects_to_login_and_back', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $this->sessionCookie = null;

    $asked = "/shops/{$shop}/status?from=a%20b";
    $r = $this->web('GET', $asked)->assertStatus(303);
    $to = $this->pathOf($r);
    expect($to)->toStartWith('/login?next=');

    $page = $this->open($to);
    expect($page['component'])->toBe('Login')
        ->and($page['props']['next'])->toBe($asked);

    $r = $this->web('POST', '/login', ['login' => Constants::OWNER_LOGIN, 'password' => Constants::OWNER_PASSWORD, 'next' => $page['props']['next']])->assertStatus(303);
    expect($this->pathOf($r))->toBe($asked);
    $page = $this->open($asked);
    expect($page['component'])->toBe('Status')
        ->and($page['props']['currentShop']['name'])->toBe('Main');
});

test('as6_2_bad_credentials_one_generic_message_then_rate_limited', function () {
    $this->setupOwner();
    $this->sessionCookie = null;
    $this->open('/login');

    $tries = [
        ['login' => Constants::OWNER_LOGIN, 'password' => 'nope-nope'],
        ['login' => 'nobody', 'password' => Constants::OWNER_PASSWORD],
    ];
    $alerts = [];
    foreach ($tries as $fields) {
        $r = $this->web('POST', '/login', $fields)->assertStatus(303);
        // The login is kept; the password never is.
        expect(session()->getOldInput())->toBe(['login' => $fields['login']]);
        $page = $this->follow($r);
        expect($page['component'])->toBe('Login')
            ->and($page['props']['errors']['_code'])->toBe('bad_credentials')
            ->and(json_encode($page))->not->toContain(Constants::OWNER_PASSWORD)
            ->and(json_encode($page))->not->toContain('nope-nope');
        $alerts[] = $page['props']['errors']['_form'];
    }
    // The message must not say which part was wrong.
    expect($alerts)->toBe(array_fill(0, 2, 'Sign-in failed. Check the login and password.'));

    $page = null;
    for ($i = 0; $i < 5; $i++) {
        $page = $this->follow($this->web('POST', '/login', $tries[0]));
        if ($page['props']['errors']['_code'] === 'rate_limited') {
            break;
        }
    }
    expect($page['props']['errors']['_code'])->toBe('rate_limited')
        ->and($page['props']['errors']['_form'])->toBe('Too many attempts — wait a minute and try again.')
        ->and($this->sessionCookie)->toBeNull();
});

test('signing_in_goes_to_next_and_an_unsafe_next_goes_home', function () {
    $this->setupOwner();
    foreach (['/shops/new?x=a%20b' => '/shops/new?x=a%20b', '//evil.example/x' => '/', 'https://evil.example/' => '/', '/\\evil' => '/'] as $next => $to) {
        $this->sessionCookie = null;
        $page = $this->open('/login?next='.urlencode($next));
        expect($page['props']['next'])->toBe($to);
        $r = $this->web('POST', '/login', ['login' => Constants::OWNER_LOGIN, 'password' => Constants::OWNER_PASSWORD, 'next' => $next])->assertStatus(303);
        expect($this->pathOf($r))->toBe($to)
            ->and($this->sessionCookie)->not->toBeNull();
    }
});

test('as6_3_logout_ends_session_and_live_feed', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $status = "/shops/{$shop}/status";
    expect($this->open($status)['component'])->toBe('Status');
    $old = $this->sessionCookie;

    $r = $this->web('POST', '/logout')->assertStatus(303);
    expect($this->pathOf($r))->toBe('/login')
        ->and($this->sessionCookie)->toBeNull('cookie cleared');
    expect($this->pathOf($this->web('GET', $status)->assertStatus(303)))->toStartWith('/login?next=');

    // The old cookie is dead on the server too: pages and the live feed refuse it.
    $this->sessionCookie = $old;
    expect($this->pathOf($this->web('GET', $status)->assertStatus(303)))->toStartWith('/login?next=');
    $this->api('GET', "/api/shops/{$shop}/live", cookie: $old)->assertStatus(401);
});
