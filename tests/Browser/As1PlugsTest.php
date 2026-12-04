<?php

declare(strict_types=1);

// T081 (browser half): 005 US1 plugs in a real browser: a scan, adding a found plug, adding one
// by hand, and switching one off through its confirm. The feature half is
// tests/Feature/Ui/As1PlugsTest.php.

use App\Drivers\Fake\FakeDriver;
use Tests\Support\Constants;

const SECOND_MAC = 'AA:BB:CC:DD:EE:02';
const SECOND_IP = '192.168.1.51';

/** Owner, shop "Main" with an account and machine "Washer 1"; two plugs on the fake LAN. */
function plugsBrowserShop(object $t): object
{
    $t->withOwner();
    $shop = $t->createShop('Main');
    $account = $t->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    $machine = $t->createMachine($shop, 'Washer 1');
    $t->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);
    $t->addPlug(SECOND_IP, SECOND_MAC);

    return (object) compact('shop', 'account', 'machine');
}

function registeredMacs(object $t, int $shop): array
{
    return array_column($t->apiGet("/api/shops/{$shop}/devices")->json(), 'mac');
}

test('as1_6_as1_8_scan_then_add_a_found_plug_in_the_browser', function () {
    $s = plugsBrowserShop($this);
    $page = $this->signIn("/shops/{$s->shop}/plugs");

    $page->click(self::button('Scan the network'));
    $row = "li[data-mac='".Constants::PLUG_MAC."']";
    expect($this->until($page, "location.pathname.endsWith('/plugs/scan') && document.querySelectorAll('li[data-mac]').length === 2", 5))
        ->not->toBeNull('scan did not list both plugs: '.$page->script('document.querySelector("main").innerText'));

    $page->click("{$row} button[type=submit]");
    $start = microtime(true);
    while (! in_array(Constants::PLUG_MAC, registeredMacs($this, $s->shop), true) && microtime(true) - $start < 5) {
        $page->wait(0.1);
    }
    expect(registeredMacs($this, $s->shop))->toBe([Constants::PLUG_MAC]);
});

test('register_by_hand_in_the_browser', function () {
    $s = plugsBrowserShop($this);
    $page = $this->signIn("/shops/{$s->shop}/plugs");

    $page->fill('#register-mac', strtolower(SECOND_MAC))
        ->fill('#register-ip', SECOND_IP)
        ->select('#register-driver', FakeDriver::DRIVER)
        ->select('#register-account', (string) $s->account)
        ->click(self::button('Add the plug'));
    $start = microtime(true);
    while (registeredMacs($this, $s->shop) === [] && microtime(true) - $start < 5) {
        $page->wait(0.1);
    }
    expect(registeredMacs($this, $s->shop))->toBe([SECOND_MAC])
        ->and($this->until($page, "document.querySelector('main').textContent.includes('".SECOND_MAC."')", 5))->not->toBeNull('plug not listed');
});

test('disable_a_plug_through_its_confirm_in_the_browser', function () {
    $s = $this->seedBrowser();
    $page = $this->signIn("/shops/{$s->shop}/plugs");

    $page->click("#plug-{$s->device} >> ".self::button('Disable'));
    expect($this->until($page, "document.querySelector('[role=alertdialog]') !== null", 5))->not->toBeNull('no confirm');
    $page->click('[role=alertdialog] >> '.self::button('Disable plug'));
    expect($this->until($page, "document.querySelector('[role=alertdialog]') === null", 5))->not->toBeNull('confirm stayed open');

    $start = microtime(true);
    while ($this->scalar('SELECT enabled FROM devices WHERE id = ?', [$s->device]) !== 0 && microtime(true) - $start < 5) {
        $page->wait(0.1);
    }
    expect($this->scalar('SELECT enabled FROM devices WHERE id = ?', [$s->device]))->toBe(0);
});
