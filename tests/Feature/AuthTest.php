<?php

declare(strict_types=1);

use App\Actions\Sessions;
use Tests\Support\Constants;

// T031: port of crates/wattlark-server/tests/auth.rs (T012): setup and sessions
// (contracts/http-api.md "Setup and sessions", compat.md §5).

test('setup_only_from_loopback', function () {
    $r = $this->setupOwner(from: Constants::REMOTE_IP);
    expect($r->status())->toBe(403)
        ->and($r->json('error'))->toBe('not_local', $r->getContent())
        ->and($this->countRows('users'))->toBe(0);
});

test('setup_only_once_and_audited_once', function () {
    $this->withOwner();
    $r = $this->setupOwner('second', 'another-password-1');
    expect($r->status())->toBe(409)
        ->and($r->json('error'))->toBe('already_set_up')
        ->and($this->countRows('users'))->toBe(1);

    $rows = DB::select('SELECT actor_user_id, entity, action, data FROM audit_log');
    expect($rows)->toHaveCount(1);
    expect([$rows[0]->actor_user_id, $rows[0]->entity, $rows[0]->action])->toBe([null, 'user', 'create'])
        ->and($rows[0]->data)->not->toContain(Constants::OWNER_PASSWORD);
});

test('setup_validates_login_and_password', function () {
    foreach (['ab', ' owner', str_repeat('x', 65)] as $login) {
        $r = $this->setupOwner($login);
        expect($r->status())->toBe(400, "login \"$login\"")
            ->and($r->json('error'))->toBe('invalid');
    }
    expect($this->setupOwner(password: 'short')->status())->toBe(400)
        ->and($this->countRows('users'))->toBe(0)
        ->and($this->setupOwner(str_repeat('x', 64))->status())->toBe(201);
});

test('setup_response_sets_an_http_only_cookie', function () {
    $r = $this->setupOwner();
    expect($r->status())->toBe(201)
        ->and($r->json('user.login'))->toBe(Constants::OWNER_LOGIN);
    $raw = $r->headers->get('set-cookie');
    expect($raw)->toStartWith('wl_session=')
        ->toContain('HttpOnly')
        ->toContain('SameSite=Strict')
        ->and($r->getContent())->not->toContain(Constants::OWNER_PASSWORD);
    // compat.md §5: the exact attributes, no Secure.
    expect($raw)->toMatch('/^wl_session=[0-9a-f]{64}; HttpOnly; SameSite=Strict; Path=\/; Max-Age=43200$/');
});

test('login_with_bad_password_is_401', function () {
    $this->withOwner();
    $r = $this->login(Constants::OWNER_LOGIN, 'wrong-password-99');
    expect($r->status())->toBe(401)
        ->and($r->json('error'))->toBe('bad_credentials')
        ->and($r->headers->get('set-cookie'))->toBeNull();
    expect($this->login('nobody', Constants::OWNER_PASSWORD)->status())->toBe(401);
    $r = $this->login();
    expect($r->status())->toBe(200)
        ->and($r->headers->get('set-cookie'))->not->toBeNull();
});

test('login_is_rate_limited_per_minute', function () {
    $this->withOwner();
    for ($i = 0; $i < 5; $i++) {
        expect($this->login(Constants::OWNER_LOGIN, 'wrong-password-99')->status())->toBe(401);
    }
    $r = $this->login();
    expect($r->status())->toBe(429, $r->getContent())
        ->and($r->json('error'))->toBe('rate_limited');
    $this->advance(60_001);
    expect($this->login()->status())->toBe(200);
});

test('me_requires_a_session_and_returns_the_user', function () {
    $this->withOwner();
    $r = $this->apiGet('/api/me');
    expect($r->status())->toBe(200)
        ->and($this->keysOf($r->json('user')))->toBe(['id', 'login', 'role'])
        ->and($r->json('user.role'))->toBe('owner');

    expect($this->anonymous('GET', '/api/me')->status())->toBe(401)
        ->and($this->api('GET', '/api/me', cookie: 'deadbeef')->status())->toBe(401);
});

test('session_expires', function () {
    $this->withOwner();
    $this->advance(Sessions::SESSION_MS - 1000);
    expect($this->apiGet('/api/me')->status())->toBe(200);
    $this->advance(2000);
    expect($this->apiGet('/api/me')->status())->toBe(401);
});

test('logout_ends_the_session', function () {
    $this->withOwner();
    $r = $this->apiPost('/api/logout');
    expect($r->status())->toBe(204, $r->getContent())
        ->and($r->headers->get('set-cookie'))->toBe('wl_session=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0');
    expect($this->apiGet('/api/me')->status())->toBe(401)
        ->and($this->countRows('sessions'))->toBe(0);
});

test('unknown_routes_are_json_404', function () {
    $this->withOwner();
    $r = $this->apiGet('/api/nope');
    expect($r->status())->toBe(404)
        ->and($r->json('error'))->toBe('not_found');
});
