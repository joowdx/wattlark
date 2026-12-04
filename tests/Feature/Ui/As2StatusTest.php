<?php

declare(strict_types=1);

// T083: crates/wattlark-server/tests/ui_us2_status.rs on the Inertia screen. The Rust tests read
// the rendered table; here the same facts come from the `Status` props, which the page renders
// and `useLiveShop` keeps current. `sc008_status_for_20_machines_under_2s` moves to
// tests/Browser/Sc008StatusBudgetTest.php (T094).

use App\Drivers\DriverError;
use App\Drivers\Fake\PlugState;
use Tests\Support\Constants;

/** The device row of `$device` among the page's machines and unassigned plugs. */
function statusDevice(array $page, int $device): ?array
{
    foreach ($page['props']['machines'] as $m) {
        if (($m['device']['id'] ?? null) === $device) {
            return $m['device'] + ['machine_id' => $m['id']];
        }
    }
    foreach ($page['props']['unassigned'] as $d) {
        if ($d['id'] === $device) {
            return $d + ['machine_id' => null];
        }
    }

    return null;
}

test('as2_1_status_lists_values_and_ages', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $last = $this->lastReadingMs($f->device);

    $page = $this->open("/shops/{$f->shop}/status");
    expect($page['component'])->toBe('Status');
    $d = statusDevice($page, $f->device);
    expect($d['machine_id'])->toBe($f->machine)
        ->and($d['state'])->toBe('recording')
        // JSON gives 2.0 as 2: compare loosely.
        ->and($d['last_reading'])->toEqual([
            'ts_ms' => $last, 'power_w' => 2.0, 'voltage_v' => 230.0, 'current_a' => 0.01, 'relay_on' => true,
        ]);
    // What the live hook needs: the server's time and the shop's gap threshold.
    expect($page['props']['server_now_ms'])->toBe($this->now())
        ->and($page['props']['threshold_ms'])->toBe(10_000);
});

test('as2_2_gap_shows_cause_in_words_and_start', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $f->plug->set(fn (PlugState $p) => $p->failure = DriverError::unreachable('no answer'));
    $this->runSecs(15);
    $gap = collect($this->eventsFor($f->device))->firstWhere('kind', 'gap');
    expect($gap)->not->toBeNull();

    $d = statusDevice($this->open("/shops/{$f->shop}/status"), $f->device);
    expect($d['state'])->toBe('gap')
        ->and($d['gap_cause'])->toBe('plug_unreachable')
        ->and($d['since_ms'])->toBe($gap->startedMs);
    // The page says it in words from the shared labels.
    expect($this->open("/shops/{$f->shop}/status")['props']['labels']['causes']['plug_unreachable'])
        ->toBe('Plug not answering on the network');
});

test('as2_4_unassigned_plugs_grouped', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $account = $this->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    $machine = $this->createMachine($shop, 'Washer 1');
    $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);
    $this->scan($shop, $account);
    $device = $this->register($shop, $account, Constants::PLUG_MAC, null)->json('id');
    $this->runSecs(3);

    $page = $this->open("/shops/{$shop}/status");
    // The machine has no plug; the plug has no machine and sits in its own group.
    $m = collect($page['props']['machines'])->firstWhere('id', $machine);
    expect($m['device'])->toBeNull()
        ->and(array_column($page['props']['unassigned'], 'id'))->toBe([$device]);
    $d = $page['props']['unassigned'][0];
    expect($d['mac'])->toBe(Constants::PLUG_MAC)
        ->and($d['ip'])->toBe(Constants::PLUG_IP)
        ->and($d['last_reading']['power_w'])->toEqual(2.0);
});

test('as2_5_needs_password_banner_links_to_reenter', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $f->plug->set(fn (PlugState $p) => $p->password = 'changed-in-the-app-9');
    $this->runSecs(15);

    $page = $this->open("/shops/{$f->shop}/status");
    $banner = collect($page['props']['banners'])->firstWhere('kind', 'needs_password');
    expect($banner['text'])->toContain(Constants::TAPO_LOGIN)
        ->and($banner['href'])->toBe("/shops/{$f->shop}/accounts#account-{$f->account}");
    $d = statusDevice($page, $f->device);
    expect($d['state'])->toBe('gap')
        ->and($d['gap_cause'])->toBe('auth_failed');
});

test('unreachable_plug_suggests_scanning_its_ip', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    // On another subnet, the plug got a new address the server cannot find by itself.
    $this->lan()->movePlug(Constants::PLUG_IP, '192.168.5.77');
    $this->lan()->beyondBroadcast('192.168.5.77');
    $this->runSecs(15);

    $d = statusDevice($this->open("/shops/{$f->shop}/status"), $f->device);
    // The page links "Scan its IP" to /plugs#scan for exactly this state.
    expect($d['state'])->toBe('gap')
        ->and($d['gap_cause'])->toBe('plug_unreachable');
});

test('status_of_an_unknown_shop_is_not_found', function () {
    $this->withOwner();
    $this->web('GET', '/shops/999/status')->assertStatus(404);
});
