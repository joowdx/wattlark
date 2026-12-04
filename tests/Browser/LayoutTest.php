<?php

declare(strict_types=1);

// T093: crates/wattlark-browser-tests/tests/layout.rs in a real browser. 005's success criteria
// carry the `f005_` prefix so the parity report maps them to 005, not 001.

use App\Drivers\DriverError;
use Tests\Support\Constants;

const TYPED_PASSWORD = 'typed-in-the-browser-1';

/** Every page of the seeded shop, plus /system and /shops/new. */
function shopPages(int $shop): array
{
    return [
        ...array_map(fn ($p) => "/shops/{$shop}/{$p}", ['status', 'machines', 'plugs', 'accounts', 'events', 'settings']),
        '/system',
        '/shops/new',
    ];
}

test('f005_sc005_no_password_in_browser_storage', function () {
    $s = $this->seedBrowser();
    $page = $this->signIn("/shops/{$s->shop}/accounts");

    // Re-enter the account's password through its form, as the owner would.
    $page->click("#account-{$s->account} button[aria-controls]")
        ->fill("#account-{$s->account} input[name=password]", TYPED_PASSWORD)
        ->click(self::button('Save the password'));
    expect($this->until($page, "document.querySelector('#account-{$s->account} input[name=password]')?.value === ''", 5))
        ->not->toBeNull('password not saved: '.$page->script("document.getElementById('account-{$s->account}').innerText"));

    foreach (shopPages($s->shop) as $path) {
        $page->navigate($path);
    }
    $all = (string) $page->script('JSON.stringify([Object.entries(localStorage), Object.entries(sessionStorage), document.cookie])');
    $cookies = $this->cookies($page);
    expect($cookies)->not->toBeEmpty('no session cookie seen');
    foreach ($cookies as $c) {
        $all .= " {$c['name']}={$c['value']}";
    }
    foreach ([Constants::TAPO_PASSWORD, TYPED_PASSWORD, Constants::OWNER_PASSWORD] as $pw) {
        expect($all)->not->toContain($pw);
    }
});

test('f005_sc006_phone_width_no_sideways_scroll_and_axe_clean', function () {
    $s = $this->seedBrowser();
    $page = $this->signIn("/shops/{$s->shop}/status")->resize(360, 800);

    foreach ([...shopPages($s->shop), 'scan'] as $path) {
        if ($path === 'scan') {
            // The scan results, too.
            $page->navigate("/shops/{$s->shop}/plugs")->click(self::button('Scan the network'));
            expect($this->until($page, "location.pathname.endsWith('/plugs/scan') && document.querySelector('[data-mac]') !== null", 5))
                ->not->toBeNull('no scan results');
        } else {
            $page->navigate($path);
        }
        expect($page->script('window.innerWidth'))->toBe(360, $path)
            ->and($page->script('document.documentElement.scrollWidth <= document.documentElement.clientWidth'))
            ->toBeTrue("{$path} scrolls sideways at 360 px");
        // Level 1: serious and critical, as in Rust.
        $page->assertNoAccessibilityIssues(1);
    }
});

// FR-019: US1 from setup to a registered plug with the keyboard alone.
test('fr019_keyboard_only_us1', function () {
    $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);
    $page = visit('/setup');

    $this->tabTo($page, '#setup-login');
    $this->typeKeys($page, Constants::OWNER_LOGIN);
    $this->tabTo($page, '#setup-password');
    $this->typeKeys($page, Constants::OWNER_PASSWORD);
    $this->tabTo($page, '#setup-password2');
    $this->typeKeys($page, Constants::OWNER_PASSWORD);
    $this->enter($page);
    expect($this->until($page, "location.pathname === '/shops/new'", 5))->not->toBeNull('setup did not finish');

    $this->tabTo($page, '#shop-name');
    $this->typeKeys($page, 'Main');
    $this->enter($page);
    expect($this->until($page, "location.pathname.endsWith('/status')", 5))->not->toBeNull('shop not created');
    $shop = $page->script("Number(location.pathname.split('/')[2])");

    $this->tabTo($page, "nav[aria-label=Main] a[href\$='/shops/{$shop}/machines']");
    $this->enter($page);
    expect($this->until($page, "location.pathname.endsWith('/machines')", 5))->not->toBeNull();
    if ($page->script("document.getElementById('machine-name') === null")) {
        $this->tabTo($page, 'button', "el.textContent === 'Add machine'");
        $this->enter($page);
    }
    $this->tabTo($page, '#machine-name');
    $this->typeKeys($page, 'Washer 1');
    $this->enter($page);
    expect($this->until($page, "document.querySelector('[id^=machine-]:not(#machine-name):not(#machine-kind)') !== null", 5))
        ->not->toBeNull('machine not added');

    $this->tabTo($page, "nav[aria-label=Setup] a[href\$='/shops/{$shop}/accounts']");
    $this->enter($page);
    expect($this->until($page, "location.pathname.endsWith('/accounts')", 5))->not->toBeNull();
    $this->tabTo($page, '#account-login');
    $this->typeKeys($page, Constants::TAPO_LOGIN);
    $this->tabTo($page, '#account-password');
    $this->typeKeys($page, Constants::TAPO_PASSWORD);
    $this->enter($page);
    expect($this->until($page, "document.querySelector('li[id^=account-]') !== null", 5))
        ->not->toBeNull('account not added');

    $this->tabTo($page, "nav[aria-label=Setup] a[href\$='/shops/{$shop}/plugs']");
    $this->enter($page);
    expect($this->until($page, "location.pathname.endsWith('/plugs')", 5))->not->toBeNull();
    $this->tabTo($page, '#scan button[type=submit]');
    $this->enter($page);
    $row = "[data-mac='".Constants::PLUG_MAC."']";
    expect($this->until($page, "document.querySelector(\"{$row} button[type=submit]\") !== null", 5))
        ->not->toBeNull('plug not found by the scan');
    $this->tabTo($page, "{$row} button[type=submit]");
    $this->enter($page);

    $registered = "fetch('/api/shops/{$shop}/devices').then(r => r.json()).then(d => d.some(x => x.mac === '".Constants::PLUG_MAC."'))";
    $start = microtime(true);
    while ($page->script($registered) !== true && microtime(true) - $start < 5) {
        $page->wait(0.1);
    }
    expect($page->script($registered))->toBeTrue('plug not registered');
});

// FR-022: a double-click on a submit button sends the form once. The request is held so the
// second click lands while the first submit is still pending, as on a slow shop network.
test('fr022_double_click_submits_once', function () {
    $s = $this->seedBrowser();
    $page = $this->signIn("/shops/{$s->shop}/machines");
    if ($page->script("document.getElementById('machine-name') === null")) {
        $page->click(self::button('Add machine'));
    }
    $page->fill('#machine-name', 'Dryer 1');
    $this->holdWrites($page, 700);

    $page->page()->locator('form:has(#machine-name) button[type=submit]')->dblclick();
    expect($this->until($page, "document.body.textContent.includes('Dryer 1 added.')", 5))
        ->not->toBeNull('machine not added: '.json_encode($page->script('window.__writes')).' '.$page->script('document.querySelector("main").innerText'));
    $page->wait(1);
    $posts = array_filter($page->script('window.__writes') ?? [], fn ($w) => $w === "POST /shops/{$s->shop}/machines");
    expect($posts)->toHaveCount(1, 'the form was sent more than once');
    expect($this->scalar("SELECT COUNT(*) FROM machines WHERE name = 'Dryer 1'"))->toBe(1);
});

// AS1-6: the scan button says it is working while the scan runs.
test('as1_6_scan_button_shows_busy_label', function () {
    $s = $this->seedBrowser();
    $page = $this->signIn("/shops/{$s->shop}/plugs");
    $this->holdWrites($page, 1500);

    $page->click(self::button('Scan the network'));
    $busy = "(() => { const b = document.querySelector('#scan button[type=submit]'); return b !== null && b.textContent === 'Scanning…' && b.getAttribute('aria-busy') === 'true' && b.disabled; })()";
    expect($this->until($page, $busy, 1))->not->toBeNull('no busy label: '.$page->script("document.querySelector('#scan button[type=submit]')?.outerHTML"));
});

// FR-019: a machine's state changes and the disconnected banner are announced.
test('fr019_live_regions', function () {
    $s = $this->seedBrowser();
    $this->runSecs(2);
    $page = $this->signIn("/shops/{$s->shop}/status", live: true);
    $live = "(el => el !== null && el.closest('[aria-live], [role=status], [role=alert]') !== null)";
    $state = "document.querySelector('#device-{$s->device} [data-state]')";

    expect($this->pump($page, "{$state}?.textContent === 'Recording'", 5))->not->toBeNull('not recording');
    expect($page->script("{$live}({$state})"))->toBeTrue();

    $s->plug->set(fn ($p) => $p->failure = DriverError::unreachable('gone'));
    expect($this->pump($page, "{$state}.textContent.includes('Not recording')", 10))
        ->not->toBeNull('gap not shown: '.$page->script("{$state}.textContent"));
    expect($page->script("{$live}({$state})"))->toBeTrue();

    $page->page()->context()->setOffline(true);
    $banner = "[...document.querySelectorAll('[role=status]')].find(e => e.textContent.includes('Disconnected')) ?? null";
    expect($this->pump($page, "({$banner}) !== null", 5))->not->toBeNull('no disconnected banner');
    expect($page->script("{$live}({$banner})"))->toBeTrue();
    $page->page()->context()->setOffline(false);
});
