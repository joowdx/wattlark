<?php

declare(strict_types=1);

// T078: the Inertia `Error` page for 403, 404 and 500 outside the JSON API.

use Illuminate\Testing\TestResponse;
use Tests\TestCase;

beforeEach(function () {
    $this->probeRoutes();
    config(['app.debug' => false]);
});

/** @return array{0: int, 1: string} the page's status and message, after checking the component */
function errorPage(TestCase $t, TestResponse $r): array
{
    $page = $t->pageOf($r);
    expect($page['component'])->toBe('Error');

    return [$page['props']['status'], $page['props']['message']];
}

test('an_unknown_address_is_404_signed_in_or_not', function () {
    $r = $this->web('GET', '/no/such/page');
    $r->assertNotFound();
    expect(errorPage($this, $r))->toBe([404, 'That page does not exist.']);

    $this->withOwner();
    $r = $this->web('GET', '/no/such/page', inertia: true);
    $r->assertNotFound();
    expect($r->headers->get('X-Inertia'))->toBe('true')
        ->and(errorPage($this, $r))->toBe([404, 'That page does not exist.']);
});

test('a_refusal_on_a_get_is_the_error_page_with_its_status', function () {
    $this->withOwner();
    $r = $this->web('GET', '/_probe/refused');
    $r->assertNotFound();

    expect(errorPage($this, $r))->toBe([404, 'That item does not exist.']);
});

test('a_403_is_the_error_page', function () {
    $this->withOwner();
    $r = $this->web('GET', '/_probe/forbidden');
    $r->assertForbidden();

    expect(errorPage($this, $r))->toBe([403, 'That action was refused.']);
});

test('a_server_fault_is_500_without_its_details', function () {
    $this->withOwner();
    $r = $this->web('GET', '/_probe/boom');
    $r->assertStatus(500);

    expect(errorPage($this, $r))->toBe([500, 'Something went wrong on the server.'])
        ->and((string) $r->getContent())->not->toContain('secret detail')
        ->and((string) $r->getContent())->not->toContain('/var/data');
});

test('a_wrong_method_is_the_error_page', function () {
    $this->withOwner();
    $r = $this->web('DELETE', '/_probe/page');
    $r->assertStatus(405);

    expect(errorPage($this, $r))->toBe([405, 'That action is not allowed.']);
});

test('the_json_api_keeps_its_error_bodies', function () {
    $this->withOwner();
    $r = $this->apiGet('/api/no-such');

    expect($r->status())->toBe(404)
        ->and($r->getContent())->toBe('{"error":"not_found","message":"not found"}');
});
