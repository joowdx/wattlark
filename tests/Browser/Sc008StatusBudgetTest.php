<?php

declare(strict_types=1);

// T094 (R24): the status page of a 20-machine shop shows data in under 2 s with the browser's
// CPU slowed 4×, as on a shop-class machine. Timed from the start of navigation to the moment
// every card shows a reading.

use Tests\Support\Constants;

const BUDGET_MACHINES = 20;
const BUDGET_S = 2.0;

/** Owner, shop "Main", 20 machines each with its own plug, and a few seconds of readings. */
function twentyMachineShop(object $t): int
{
    $t->withOwner();
    $shop = $t->createShop('Main');
    $account = $t->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    for ($i = 1; $i <= BUDGET_MACHINES; $i++) {
        $t->addPlug('192.168.1.'.(100 + $i), sprintf('AA:BB:CC:DD:EF:%02X', $i));
    }
    expect($t->scan($shop, $account)->status())->toBe(200);
    for ($i = 1; $i <= BUDGET_MACHINES; $i++) {
        $machine = $t->createMachine($shop, "Washer {$i}");
        $r = $t->register($shop, $account, sprintf('AA:BB:CC:DD:EF:%02X', $i), $machine);
        expect($r->status())->toBe(201, $r->getContent());
    }
    $t->runSecs(2);

    return $shop;
}

/** Seconds from navigating to the status page until all 20 cards show a reading, CPU 4× slower. */
function timeStatusPage(object $t, int $shop): float
{
    $page = $t->signIn('/system');
    $t->throttleCpu($page, 4);
    $ready = "document.querySelectorAll('article[id^=device-][data-state=recording]').length === ".BUDGET_MACHINES
        ." && [...document.querySelectorAll('article[id^=device-]')].every(a => /\\d W/.test(a.textContent))";

    $start = microtime(true);
    $page->navigate("/shops/{$shop}/status");
    $t->until($page, $ready, 10);
    $took = microtime(true) - $start;
    expect($page->script($ready))->toBeTrue('not all 20 machines show a reading: '
        .$page->script("document.querySelectorAll('article[id^=device-]').length"));

    return $took;
}

test('f005_sc008_status_20_machines_shows_data_under_2s', function () {
    $took = timeStatusPage($this, twentyMachineShop($this));
    expect($took)->toBeLessThan(BUDGET_S, sprintf('took %.2f s', $took));
});

test('f006_us2_as3_status_page_20_machines_under_2s', function () {
    $took = timeStatusPage($this, twentyMachineShop($this));
    expect($took)->toBeLessThan(BUDGET_S, sprintf('took %.2f s', $took));
});

test('f006_sc004_status_page_20_machines_opens_under_2s', function () {
    $took = timeStatusPage($this, twentyMachineShop($this));
    expect($took)->toBeLessThan(BUDGET_S, sprintf('took %.2f s', $took));
});
