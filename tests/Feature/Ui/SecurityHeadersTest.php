<?php

declare(strict_types=1);

// T071: the root view and the headers of contracts/ui-pages.md Conventions, on first loads,
// Inertia visits and error pages; the JSON API keeps its own headers.

use Illuminate\Testing\TestResponse;

const UI_CSP = "default-src 'self'; script-src 'self'; style-src 'self' 'nonce-%s'; connect-src 'self'; img-src 'self' data:; font-src 'self'; frame-ancestors 'none'";

beforeEach(function () {
    $this->probeRoutes();
    $this->withOwner();
});

/** The nonce of a response's CSP, after checking the whole policy and the other headers. */
function securedNonce(TestResponse $r): string
{
    $csp = (string) $r->headers->get('Content-Security-Policy');
    expect(preg_match("/'nonce-([A-Za-z0-9+\/=_-]{16,})'/", $csp, $m))->toBe(1, $csp)
        ->and($csp)->toBe(sprintf(UI_CSP, $m[1]))
        ->and(array_map('trim', explode(',', (string) $r->headers->get('Cache-Control'))))->toContain('no-store')
        ->and($r->headers->get('Cache-Control'))->not->toContain('public')
        ->and($r->headers->get('X-Content-Type-Options'))->toBe('nosniff');

    return $m[1];
}

test('first_load_is_the_root_view_with_a_json_page_and_the_nonce_meta', function () {
    $r = $this->web('GET', '/_probe/page');
    $r->assertOk();
    $nonce = securedNonce($r);
    $html = (string) $r->getContent();

    expect($html)->toContain('<meta name="csp-nonce" content="'.$nonce.'">')
        ->and($html)->toContain('<script data-page="app" type="application/json">')
        ->and($html)->toContain('<div id="app"></div>')
        ->and($html)->toStartWith('<!DOCTYPE html>')
        // No inline script that executes, and no inline style attribute or element.
        ->and(preg_match('#<script(?![^>]*type="application/json")(?![^>]*\bsrc=)[^>]*>#i', $html))->toBe(0, $html)
        ->and(preg_match('#<style|\sstyle=#i', $html))->toBe(0, $html);
    expect($this->pageOf($r)['component'])->toBe('Error');
});

test('every_response_gets_a_fresh_nonce', function () {
    $a = securedNonce($this->web('GET', '/_probe/page'));
    $b = securedNonce($this->web('GET', '/_probe/page'));

    expect($a)->not->toBe($b);
});

test('inertia_visits_carry_the_same_headers', function () {
    $r = $this->web('GET', '/_probe/page', inertia: true);
    $r->assertOk();
    securedNonce($r);

    expect($r->headers->get('X-Inertia'))->toBe('true')
        ->and($r->json('component'))->toBe('Error');
});

test('redirects_and_error_pages_carry_them_too', function () {
    securedNonce($this->web('POST', '/_probe/flash')->assertStatus(303));
    securedNonce($this->web('GET', '/no/such/page')->assertNotFound());
    $this->sessionCookie = null;
    securedNonce($this->web('GET', '/_probe/page')->assertStatus(303));
});

test('the_json_api_keeps_its_headers', function () {
    $r = $this->apiGet('/api/shops');
    $r->assertOk();

    expect($r->headers->has('Content-Security-Policy'))->toBeFalse()
        ->and($r->headers->has('X-Content-Type-Options'))->toBeFalse()
        ->and($r->headers->get('Content-Type'))->toBe('application/json');
});
