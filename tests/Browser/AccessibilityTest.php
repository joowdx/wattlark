<?php

declare(strict_types=1);

// T093 (R23): every page of the owner screens at phone and desktop width. The pages come from
// the routes, so a new page cannot skip these checks.

use Illuminate\Support\Facades\Route;
use Tests\Support\Constants;

/** Every signed-in GET page of the web routes, `{shop}` filled in. */
function routePages(int $shop): array
{
    $pages = [];
    foreach (Route::getRoutes()->getRoutes() as $route) {
        $uri = '/'.ltrim($route->uri(), '/');
        if (! in_array('GET', $route->methods(), true) || str_starts_with($uri, '/api') || ! in_array('owner:web', $route->gatherMiddleware(), true)) {
            continue;
        }
        if ($uri === '/') {
            continue; // a redirect, not a page
        }
        $path = str_replace('{shop}', (string) $shop, $uri);
        expect($path)->not->toContain('{', "{$uri}: a page with a parameter these checks cannot fill");
        $pages[] = $path;
    }
    sort($pages);

    return $pages;
}

/** No sideways scroll and no serious or critical axe finding on the open page. */
function checkPage(object $page, string $path, int $width): void
{
    expect($page->script('window.innerWidth'))->toBe($width, $path)
        ->and($page->script('document.documentElement.scrollWidth <= document.documentElement.clientWidth'))
        ->toBeTrue("{$path} scrolls sideways at {$width} px");
    $page->assertNoAccessibilityIssues(1);
}

test('f006_signed_out_pages_phone_and_desktop', function () {
    foreach ([[360, 800], [1280, 800]] as [$w, $h]) {
        $page = visit('/setup')->resize($w, $h);
        expect($page->script('location.pathname'))->toBe('/setup');
        checkPage($page, '/setup', $w);
    }

    $this->setupOwner();
    foreach ([[360, 800], [1280, 800]] as [$w, $h]) {
        $page = visit('/login')->resize($w, $h);
        checkPage($page, '/login', $w);

        // With the generic refusal shown, too.
        $page->fill('#login-login', Constants::OWNER_LOGIN)
            ->fill('#login-password', 'not-the-password')
            ->click(self::button('Sign in'));
        expect($this->until($page, "document.querySelector('[role=alert]') !== null", 5))->not->toBeNull('no refusal shown');
        checkPage($page, '/login', $w);
    }
});

test('f006_every_page_phone_and_desktop', function () {
    $s = $this->seedBrowser();
    $this->runSecs(2);
    $pages = routePages($s->shop);
    expect($pages)->toContain("/shops/{$s->shop}/status", '/system');

    $page = $this->signIn("/shops/{$s->shop}/status");
    foreach ([[360, 800], [1280, 800]] as [$w, $h]) {
        $page->resize($w, $h);
        foreach ($pages as $path) {
            if (str_ends_with($path, '/plugs/scan')) {
                // Results come from a scan.
                $page->navigate("/shops/{$s->shop}/plugs")->click(self::button('Scan the network'));
                expect($this->until($page, "location.pathname.endsWith('/plugs/scan') && document.querySelector('[data-mac]') !== null", 5))
                    ->not->toBeNull('no scan results');
            } else {
                $page->navigate($path);
                expect($page->script('location.pathname'))->toBe($path);
            }
            checkPage($page, $path, $w);
        }
    }
});

test('f006_phone_targets_at_least_44px', function () {
    $s = $this->seedBrowser();
    $page = $this->signIn("/shops/{$s->shop}/status")->resize(360, 800);
    $small = <<<'JS'
        [...document.querySelectorAll('button, input:not([type=hidden]):not([type=checkbox]):not([type=radio]), select, textarea, [data-slot=button]')]
          .filter(el => el.checkVisibility() && el.getBoundingClientRect().width > 0)
          .filter(el => el.getBoundingClientRect().height < 44)
          .map(el => (el.id ? '#' + el.id : el.tagName.toLowerCase()) + ' "' + (el.textContent || el.getAttribute('aria-label') || '').trim().slice(0, 30) + '" ' + Math.round(el.getBoundingClientRect().height) + 'px')
        JS;

    foreach (routePages($s->shop) as $path) {
        $page->navigate($path);
        $found = $page->script($small);
        expect($found)->toBe([], "{$path}: controls under 44 px on a phone: ".json_encode($found));
    }
});

// 005 SC-007: with no internet every screen loads and works. Nothing a page loads may come from
// another host, so a shop LAN with no way out serves every screen whole; and a form still sends.
test('f005_sc007_every_screen_loads_with_no_internet', function () {
    $s = $this->seedBrowser();
    $page = $this->signIn("/shops/{$s->shop}/status");
    $foreign = <<<'JS'
        [...performance.getEntriesByType('navigation'), ...performance.getEntriesByType('resource')]
          .map(e => e.name)
          .filter(u => !u.startsWith('data:') && !u.startsWith('blob:') && new URL(u).origin !== location.origin)
        JS;
    $failed = "[...performance.getEntriesByType('resource')].filter(e => e.responseStatus >= 400).map(e => e.name + ' ' + e.responseStatus)";

    foreach (['/setup', '/login'] as $path) {
        // Signed-out pages too (they redirect once the owner exists, which is still a load).
        $page->navigate($path);
        expect($page->script($foreign))->toBe([], "{$path} loads from another host");
    }
    $page = $this->signIn("/shops/{$s->shop}/status");
    foreach (routePages($s->shop) as $path) {
        if (str_ends_with($path, '/plugs/scan')) {
            $page->navigate("/shops/{$s->shop}/plugs")->click(self::button('Scan the network'));
            expect($this->until($page, "location.pathname.endsWith('/plugs/scan') && document.querySelector('[data-mac]') !== null", 5))
                ->not->toBeNull('no scan results');
        } else {
            $page->navigate($path);
        }
        expect($page->script('location.pathname'))->toBe($path)
            ->and($page->script($foreign))->toBe([], "{$path} loads from another host")
            ->and($page->script($failed))->toBe([], "{$path} failed to load a file")
            ->and($page->script("document.querySelector('main')?.innerText.trim().length > 0"))->toBeTrue("{$path} is empty");
    }

    $page->navigate("/shops/{$s->shop}/machines")->click(self::button('Add machine'))
        ->fill('#machine-name', 'Dryer 1')->click(self::button('Add the machine'));
    expect($this->until($page, "document.body.textContent.includes('Dryer 1 added.')", 5))->not->toBeNull('a form did not send');
});
