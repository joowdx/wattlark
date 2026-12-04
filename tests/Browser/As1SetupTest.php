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
