<?php

declare(strict_types=1);

// T091: crates/wattlark-server/tests/ui_security.rs on the Laravel screens: cross-site form
// posts, the sign-in `next` target, page headers and assets. Assets now live under
// /build/assets (compat §11): the hashed names come from Vite and the long cache from the
// Caddyfile, since FrankenPHP serves those files without Laravel.

use Tests\Support\Constants;

function credentials(array $extra = []): array
{
    return ['login' => Constants::OWNER_LOGIN, 'password' => Constants::OWNER_PASSWORD, ...$extra];
}

test('ui_post_cross_site_is_refused', function () {
    $this->setupOwner();
    $this->sessionCookie = null;
    $this->web('POST', '/login', credentials(), ['Sec-Fetch-Site' => 'cross-site'])->assertStatus(403);
    expect($this->sessionCookie)->toBeNull('no session from a cross-site post');

    $this->web('POST', '/login', credentials(), ['Origin' => 'http://evil.example'])->assertStatus(403);
    expect($this->sessionCookie)->toBeNull();

    // The same host in Origin is accepted.
    $this->web('POST', '/login', credentials(), ['Origin' => 'http://localhost'])->assertStatus(303);
    expect($this->sessionCookie)->not->toBeNull();
});

test('ui_next_must_be_local', function () {
    $this->setupOwner();
    foreach (['//evil.example/x', '/\\evil.example', 'http://x.example/'] as $bad) {
        $this->sessionCookie = null;
        $r = $this->web('POST', '/login', credentials(['next' => $bad]))->assertStatus(303);
        expect($this->pathOf($r))->toBe('/', $bad);
    }
    $this->sessionCookie = null;
    $r = $this->web('POST', '/login', credentials(['next' => '/system']))->assertStatus(303);
    expect($this->pathOf($r))->toBe('/system');
});

test('ui_pages_send_csp_and_no_store', function () {
    $this->withOwner();
    foreach (['/login', '/shops/new'] as $path) {
        if ($path === '/login') {
            $old = $this->sessionCookie;
            $this->sessionCookie = null;
        }
        $r = $this->web('GET', $path);
        $r->assertOk();
        $html = (string) $r->getContent();
        expect($r->headers->get('Content-Type'))->toBe('text/html; charset=utf-8', $path)
            ->and($r->headers->get('Cache-Control'))->toContain('no-store')
            ->and($r->headers->get('X-Content-Type-Options'))->toBe('nosniff');
        $csp = (string) $r->headers->get('Content-Security-Policy');
        foreach (["default-src 'self'", "script-src 'self'", "style-src 'self'", "frame-ancestors 'none'"] as $part) {
            expect($csp)->toContain($part);
        }
        expect($html)->not->toContain(' style="')
            ->and($html)->not->toContain('<script>');
        if ($path === '/login') {
            $this->sessionCookie = $old;
        }
    }
});

test('ui_unknown_asset_404', function () {
    foreach (['/assets/ui.deadbeef.css', '/assets/nope.js', '/assets/ui.css'] as $path) {
        $this->web('GET', $path)->assertNotFound();
    }
});

test('ui_assets_are_immutable_and_hashed', function () {
    $this->setupOwner();
    $this->sessionCookie = null;
    $html = (string) $this->web('GET', '/login')->assertOk()->getContent();
    expect(preg_match('#<link rel="stylesheet" href="(?:http://localhost)?/build/assets/([^"]+)"#', $html, $css))->toBe(1, $html)
        ->and(preg_match('#<script type="module" src="(?:http://localhost)?/build/assets/([^"]+)"#', $html, $js))->toBe(1, $html);

    foreach ([[$css[1], 'css'], [$js[1], 'js']] as [$name, $ext]) {
        // Vite's names: `<chunk>-<8 hash characters>.<ext>`.
        expect(preg_match('/^[A-Za-z0-9_]+-[A-Za-z0-9_-]{8}\.'.$ext.'$/', $name))->toBe(1, $name)
            ->and(is_file(public_path("build/assets/{$name}")))->toBeTrue($name);
    }

    // FrankenPHP serves /build/assets: the template marks them immutable and nosniff.
    $caddy = (string) file_get_contents(base_path('build/Caddyfile.tpl'));
    expect($caddy)->toContain('@assets path /build/assets/*')
        ->and($caddy)->toContain('header @assets Cache-Control "public, max-age=31536000, immutable"')
        ->and($caddy)->toContain('X-Content-Type-Options nosniff');
});

test('no_password_in_props_flash_old_input_or_url', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $secret = Constants::TAPO_PASSWORD;
    $this->open("/shops/{$shop}/accounts");

    // A refused form keeps the login but never the password.
    $r = $this->web('POST', "/shops/{$shop}/accounts", ['vendor' => 'tplink', 'login' => '', 'password' => $secret])->assertStatus(303);
    expect($r->headers->get('Location'))->not->toContain($secret)
        ->and(json_encode(session()->getOldInput()))->not->toContain($secret);
    $page = $this->follow($r);
    expect(json_encode($page))->not->toContain($secret);

    // An accepted one: the redirect, the flash and the next page hold no password.
    $r = $this->web('POST', "/shops/{$shop}/accounts", ['vendor' => 'tplink', 'login' => Constants::TAPO_LOGIN, 'password' => $secret])->assertStatus(303);
    expect($r->headers->get('Location'))->not->toContain($secret)
        ->and(json_encode(session()->all()))->not->toContain($secret);
    $page = $this->follow($r);
    expect(json_encode($page))->not->toContain($secret);
});
