<?php

declare(strict_types=1);

// T079 (browser half): 005 US1 setup and sign-in in a real browser. The feature half is
// tests/Feature/Ui/As1SetupTest.php.

use Tests\Support\Constants;

test('as1_1_setup_form_in_the_browser_refuses_a_mismatch_then_makes_the_owner', function () {
    $page = visit('/setup');
    $page->fill('#setup-login', Constants::OWNER_LOGIN)
        ->fill('#setup-password', Constants::OWNER_PASSWORD)
        ->fill('#setup-password2', 'not-the-same-password')
        ->click(self::button('Make the owner account'));
    expect($this->until($page, "document.body.textContent.includes('The two passwords do not match.')", 5))
        ->not->toBeNull('no mismatch error: '.$page->script('document.body.innerText'));
    expect($this->countRows('users'))->toBe(0)
        // Passwords are not put back in the form.
        ->and($page->script("document.getElementById('setup-password').value"))->toBe('');

    $page->fill('#setup-password', Constants::OWNER_PASSWORD)
        ->fill('#setup-password2', Constants::OWNER_PASSWORD)
        ->click(self::button('Make the owner account'));
    expect($this->until($page, "location.pathname === '/shops/new'", 5))->not->toBeNull('setup did not sign in');

    // AS1-3: the first shop becomes the current one.
    $page->fill('#shop-name', 'Main')->click(self::button('Add the shop'));
    expect($this->until($page, "/^\\/shops\\/\\d+\\/status$/.test(location.pathname)", 5))->not->toBeNull('shop not created');
    expect($page->script('document.body.innerText'))->toContain('Main');
});

test('as6_wrong_password_in_the_browser_gets_the_generic_message_then_next_is_kept', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');

    $page = visit("/shops/{$shop}/events");
    expect($this->until($page, "location.pathname === '/login'", 5))->not->toBeNull('not sent to sign in');
    $page->fill('#login-login', Constants::OWNER_LOGIN)
        ->fill('#login-password', 'not-the-password')
        ->click(self::button('Sign in'));
    expect($this->until($page, "document.body.textContent.includes('Sign-in failed. Check the login and password.')", 5))
        ->not->toBeNull('no generic refusal: '.$page->script('document.body.innerText'));
    expect($page->script("document.getElementById('login-password').value"))->toBe('');

    $page->fill('#login-password', Constants::OWNER_PASSWORD)->click(self::button('Sign in'));
    expect($this->until($page, "location.pathname === '/shops/{$shop}/events'", 5))
        ->not->toBeNull('next not kept: '.$page->script('location.href'));
});

// 005 SC-002: from first run to a recording plug on a named washer with the screens alone: no
// command line, no JSON body, no file edit. Every step below is a click or a typed field.
test('f005_sc002_setup_to_a_recording_plug_with_the_screens_only', function () {
    $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);
    $page = visit('/setup');
    $page->page()->context()->addInitScript(self::LIVE_SHIM);

    $page->fill('#setup-login', Constants::OWNER_LOGIN)
        ->fill('#setup-password', Constants::OWNER_PASSWORD)
        ->fill('#setup-password2', Constants::OWNER_PASSWORD)
        ->click(self::button('Make the owner account'));
    expect($this->until($page, "location.pathname === '/shops/new'", 5))->not->toBeNull('setup did not finish');
    $page->fill('#shop-name', 'Main')->click(self::button('Add the shop'));
    expect($this->until($page, "/^\\/shops\\/\\d+\\/status$/.test(location.pathname)", 5))->not->toBeNull('shop not created');
    $shop = $page->script("Number(location.pathname.split('/')[2])");

    $page->navigate("/shops/{$shop}/machines")->click(self::button('Add machine'))
        ->fill('#machine-name', 'Washer 1')->click(self::button('Add the machine'));
    expect($this->until($page, "document.body.textContent.includes('Washer 1 added.')", 5))->not->toBeNull('machine not added');
    $machine = $this->scalar("SELECT id FROM machines WHERE name = 'Washer 1'");

    $page->navigate("/shops/{$shop}/accounts")
        ->fill('#account-login', Constants::TAPO_LOGIN)
        ->fill('#account-password', Constants::TAPO_PASSWORD)
        ->click(self::button('Add the account'));
    expect($this->until($page, "document.querySelector('li[id^=account-]') !== null", 5))->not->toBeNull('account not added');

    $page->navigate("/shops/{$shop}/plugs")->click(self::button('Scan the network'));
    $row = "[data-mac='".Constants::PLUG_MAC."']";
    expect($this->until($page, "document.querySelector(\"{$row} button[type=submit]\") !== null", 5))->not->toBeNull('plug not found by the scan');
    $page->click("{$row} button[type=submit]");
    expect($this->until($page, "!location.pathname.endsWith('/scan') || document.querySelector(\"{$row} button[type=submit]\") === null", 5))->not->toBeNull('plug not added');
    $device = $this->scalar("SELECT id FROM devices WHERE mac = '".Constants::PLUG_MAC."'");
    expect($device)->not->toBeNull('plug not registered');

    $page->navigate("/shops/{$shop}/machines")->click(self::button('Edit Washer 1'))
        ->select("#machine-{$machine}-plug", (string) $device)
        ->click(self::button('Put this plug on'));
    expect($this->until($page, "document.getElementById('machine-{$machine}').textContent.includes('Plug assigned')", 5))
        ->not->toBeNull('plug not put on the machine');

    $page->navigate("/shops/{$shop}/status");
    $card = "document.getElementById('device-{$device}')";
    expect($this->pump($page, "{$card}?.dataset.state === 'recording' && /\\d W/.test({$card}.textContent) && {$card}.textContent.includes('Washer 1')", 10))
        ->not->toBeNull('not recording on the status page: '.$page->script('document.querySelector("main").innerText'));
});
