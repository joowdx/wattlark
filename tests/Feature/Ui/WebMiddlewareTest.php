<?php

declare(strict_types=1);

// T072: the web middleware group (research R10): the owner session's redirects, the Rust CSRF
// rule on every non-GET, the `wl_flash` session, and passwords never kept as old input.

use Tests\Support\Constants;

beforeEach(function () {
    $this->probeRoutes();
});

test('without_an_owner_every_screen_goes_to_setup', function () {
    foreach (['GET' => '/_probe/page', 'POST' => '/_probe/flash'] as $method => $path) {
        $r = $this->web($method, $path);
        $r->assertStatus(303);
        expect($r->headers->get('Location'))->toEndWith('/setup');
    }
});

test('without_a_session_get_goes_to_login_with_a_safe_next', function () {
    $this->setupOwner()->assertStatus(201);

    $r = $this->web('GET', '/_probe/shops/1/page?kind=gap&x=a%20b');
    $r->assertStatus(303);
    expect($r->headers->get('Location'))->toEndWith('/login?next=/_probe/shops/1/page%3Fkind%3Dgap%26x%3Da%2520b');

    $r = $this->web('GET', '/_probe/page', inertia: true);
    $r->assertStatus(303);
    expect($r->headers->get('Location'))->toEndWith('/login?next=/_probe/page');

    $r = $this->web('HEAD', '/_probe/page');
    $r->assertStatus(303);
    expect($r->headers->get('Location'))->toEndWith('/login?next=/_probe/page');

    foreach (['POST', 'PATCH'] as $method) {
        $r = $this->web($method, '/_probe/flash', ['name' => 'x']);
        $r->assertStatus(303);
        expect($r->headers->get('Location'))->toEndWith('/login');
    }
});

test('an_expired_or_unknown_session_is_no_session', function () {
    $this->setupOwner()->assertStatus(201);
    $this->sessionCookie = 'not-a-token';

    $r = $this->web('GET', '/_probe/page');
    $r->assertStatus(303);
    expect($r->headers->get('Location'))->toEndWith('/login?next=/_probe/page');
});

test('a_signed_in_owner_gets_the_page', function () {
    $this->withOwner();
    $r = $this->web('GET', '/_probe/page');
    $r->assertOk();

    expect($this->pageOf($r)['props']['owner'])->toBe(['id' => $this->ownerId(), 'login' => Constants::OWNER_LOGIN]);
});

test('cross_site_writes_are_refused_with_the_error_page', function () {
    $this->withOwner();
    $cases = [
        ['POST', ['Sec-Fetch-Site' => 'cross-site']],
        ['PATCH', ['Sec-Fetch-Site' => 'same-site']],
        ['PUT', ['Origin' => 'http://evil.example']],
        ['DELETE', ['Origin' => 'http://localhost:9999']],
    ];
    foreach ($cases as [$method, $headers]) {
        $r = $this->web($method, '/_probe/flash', [], $headers);
        $r->assertStatus(403);
        $page = $this->pageOf($r);
        expect($page['component'])->toBe('Error', "$method")
            ->and($page['props']['status'])->toBe(403)
            ->and($page['props']['message'])->toBe('This form was sent from another site, so it was refused.');
    }

    // Same origin, a browser that sends neither header, and any GET go through.
    $this->web('POST', '/_probe/flash', [], ['Sec-Fetch-Site' => 'same-origin'])->assertStatus(303);
    $this->web('POST', '/_probe/flash', [], ['Origin' => 'http://localhost'])->assertStatus(303);
    $this->web('POST', '/_probe/flash')->assertStatus(303);
    $this->web('GET', '/_probe/page', [], ['Sec-Fetch-Site' => 'cross-site'])->assertOk();
});

test('the_json_api_does_not_take_the_web_rules', function () {
    $this->withOwner();
    $r = $this->api('POST', '/api/shops', ['name' => 'Main', 'time_zone' => 'UTC'], headers: ['Sec-Fetch-Site' => 'cross-site']);

    expect($r->status())->toBe(201, $r->getContent())
        ->and($r->headers->get('Set-Cookie'))->toBeNull();
});

test('the_flash_cookie_is_strict_http_only_and_lives_12_hours', function () {
    $this->withOwner();
    $r = $this->web('POST', '/_probe/flash');
    $r->assertStatus(303);

    $cookies = $r->headers->getCookies();
    expect(array_map(fn ($c) => $c->getName(), $cookies))->toBe(['wl_flash']);
    $c = $cookies[0];
    expect($c->isHttpOnly())->toBeTrue()
        ->and($c->getSameSite())->toBe('strict')
        ->and($c->getPath())->toBe('/')
        ->and(abs($c->getExpiresTime() - time() - 12 * 3600))->toBeLessThan(5)
        // Not encrypted (there is no APP_KEY): the value is the bare session id.
        ->and($c->getValue())->toMatch('/^[A-Za-z0-9]{40}$/');
});

test('a_flash_message_shows_once', function () {
    $this->withOwner();
    $this->web('POST', '/_probe/flash')->assertStatus(303);

    $first = $this->pageOf($this->web('GET', '/_probe/page'));
    $second = $this->pageOf($this->web('GET', '/_probe/page'));
    expect($first['props']['flash'])->toBe(['success' => 'Saved.', 'error' => null])
        ->and($second['props']['flash'])->toBe(['success' => null, 'error' => null]);
});

test('the_flash_session_is_a_file_in_the_data_directory', function () {
    config(['session.driver' => 'file']);
    app('session')->forgetDrivers();
    $this->withOwner();
    $this->web('POST', '/_probe/flash')->assertStatus(303);

    $dir = $this->dataDir.'/storage/framework/sessions';
    expect(config('session.files'))->toBe($dir)
        ->and(is_file($dir.'/'.$this->flashCookie))->toBeTrue()
        ->and((string) file_get_contents($dir.'/'.$this->flashCookie))->toContain('Saved.')
        // The owner's sessions table holds only wl_session tokens.
        ->and($this->scalar('SELECT count(*) FROM sessions'))->toBe(1);
});

test('a_refused_form_goes_back_with_the_code_and_without_passwords', function () {
    $this->withOwner();
    $secret = 'hunter2-Secret-9';
    $r = $this->web('POST', '/_probe/form', [
        'name' => 'Main',
        'password' => $secret,
        'password_confirmation' => $secret,
        'current_password' => $secret,
    ], ['Referer' => 'http://localhost/_probe/page']);
    $r->assertStatus(303);
    expect($r->headers->get('Location'))->toBe('http://localhost/_probe/page');

    $page = $this->web('GET', '/_probe/page');
    $props = $this->pageOf($page)['props'];
    expect($props['errors'])->toBe(['name' => 'That name is already used.', '_code' => 'invalid'])
        ->and((string) $page->getContent())->not->toContain($secret)
        ->and(session()->getOldInput())->toBe([]);
});

test('old_input_keeps_fields_but_never_passwords', function () {
    $this->withOwner();
    $secret = 'hunter2-Secret-9';
    $fields = ['name' => 'Main', 'password' => $secret, 'password_confirmation' => $secret, 'current_password' => $secret];

    foreach (['/_probe/form', '/_probe/validate'] as $path) {
        $this->web('POST', $path, $fields, ['Referer' => 'http://localhost/_probe/page'])->assertRedirect();
        expect(session()->getOldInput())->toBe(['name' => 'Main'], $path)
            ->and(json_encode(session()->all()))->not->toContain($secret);
    }
});

test('a_conflict_on_a_patch_gives_its_code_with_303', function () {
    $this->withOwner();
    $r = $this->web('PATCH', '/_probe/conflict', ['device_id' => '4'], ['Referer' => 'http://localhost/_probe/page'], inertia: true);
    $r->assertStatus(303);

    $props = $this->pageOf($this->web('GET', '/_probe/page', inertia: true))['props'];
    expect($props['errors'])->toBe(['_form' => 'This plug is assigned to another machine.', '_code' => 'device_assigned_elsewhere']);
});
