<?php

declare(strict_types=1);

// T081: crates/wattlark-server/tests/ui_us1_plugs.rs on the Inertia screens. A scan is a 303 to
// the results page; a refused scan is a 303 back to Plugs with `errors._code`, where the 005 page
// answered 409, 422 or 400 itself.

use App\Drivers\Fake\FakeDriver;
use Tests\Support\Constants;

use function Amp\async;
use function Amp\delay;

/** @return object{id: int, account: int, machine: int} */
function plugsShop(object $t, string $password = Constants::TAPO_PASSWORD): object
{
    $t->withOwner();
    $id = $t->createShop('Main');

    return (object) [
        'id' => $id,
        'account' => $t->createAccount($id, Constants::TAPO_LOGIN, $password),
        'machine' => $t->createMachine($id, 'Washer 1'),
    ];
}

/** Opens Plugs, posts its scan form and gives the response. */
function scanForm(object $t, object $s, string $target): Illuminate\Testing\TestResponse
{
    $t->open("/shops/{$s->id}/plugs");

    return $t->web('POST', "/shops/{$s->id}/scan", ['account_id' => (string) $s->account, 'target' => $target]);
}

/** @return list<string> */
function foundMacs(array $page): array
{
    return array_column($page['props']['result']['found'], 'mac');
}

test('as1_6_scan_whole_network_lists_found_plugs', function () {
    $s = plugsShop($this);
    $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);
    $this->addPlug('192.168.1.51', 'AA:BB:CC:DD:EE:02');

    $plugs = $this->open("/shops/{$s->id}/plugs");
    expect($plugs['component'])->toBe('Plugs')
        ->and(array_column($plugs['props']['accounts'], 'id'))->toBe([$s->account])
        ->and($plugs['props']['devices'])->toBe([]);

    $r = scanForm($this, $s, '')->assertStatus(303);
    expect($this->pathOf($r))->toBe("/shops/{$s->id}/plugs/scan");
    $page = $this->follow($r);
    expect($page['component'])->toBe('Scan')
        ->and($page['props']['result']['target'])->toBeNull()
        ->and($page['props']['result']['account_id'])->toBe($s->account)
        ->and(foundMacs($page))->toBe([Constants::PLUG_MAC, 'AA:BB:CC:DD:EE:02']);
    $row = $page['props']['result']['found'][0];
    expect($row['ip'])->toBe(Constants::PLUG_IP)
        ->and($row['model'])->toBe(FakeDriver::MODEL)
        ->and($row['registered_device_id'])->toBeNull();
});

test('as1_7_scan_one_ip_finds_plug_on_other_subnet', function () {
    $s = plugsShop($this);
    $this->addPlug('192.168.5.20', Constants::PLUG_MAC);
    $this->lan()->beyondBroadcast('192.168.5.20');

    expect(foundMacs($this->follow(scanForm($this, $s, ''))))->toBe([]);
    $page = $this->follow(scanForm($this, $s, ' 192.168.5.20 '));
    expect(foundMacs($page))->toBe([Constants::PLUG_MAC])
        ->and($page['props']['result']['target'])->toBe('192.168.5.20')
        ->and($page['props']['result']['found'][0]['ip'])->toBe('192.168.5.20');
});

test('as1_8_register_found_plug_then_status_shows_reading', function () {
    $s = plugsShop($this);
    $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);
    $found = $this->follow(scanForm($this, $s, ''));
    $row = $found['props']['result']['found'][0];
    expect($row['driver'])->toBe(FakeDriver::DRIVER)
        ->and(array_column($found['props']['machines'], 'id'))->toContain($s->machine);

    $r = $this->web('POST', "/shops/{$s->id}/plugs", [
        'mac' => $row['mac'],
        'ip' => $row['ip'],
        'driver' => $row['driver'],
        'account_id' => (string) $s->account,
        'machine_id' => (string) $s->machine,
    ])->assertStatus(303);
    $to = (string) $r->headers->get('Location');
    expect($to)->toMatch("#/shops/{$s->id}/status\\#device-\\d+$#");
    $device = (int) substr($to, strrpos($to, '-') + 1);

    // The status page shows the plug on its machine, recording.
    $this->runSecs(3);
    $status = $this->follow($r);
    $m = collect($status['props']['machines'])->firstWhere('id', $s->machine);
    expect($status['component'])->toBe('Status')
        ->and($m['device']['id'])->toBe($device)
        ->and($m['device']['state'])->toBe('recording')
        ->and($m['device']['last_reading']['power_w'])->toEqual(2.0);

    $plugs = $this->open("/shops/{$s->id}/plugs");
    $d = collect($plugs['props']['devices'])->firstWhere('id', $device);
    expect($d['mac'])->toBe(Constants::PLUG_MAC)
        ->and($d['machine_id'])->toBe($s->machine)
        ->and(collect($plugs['props']['machines'])->firstWhere('id', $s->machine)['name'])->toBe('Washer 1');

    $again = $this->follow(scanForm($this, $s, ''));
    expect($again['props']['result']['found'][0]['registered_device_id'])->toBe($device)
        ->and($again['props']['result']['found'][0]['machine_name'])->toBe('Washer 1');
});

test('as1_9_refused_password_shows_reenter_form', function () {
    $s = plugsShop($this, 'not-the-plug-password');
    $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);

    $r = scanForm($this, $s, '')->assertStatus(303);
    expect($this->pathOf($r))->toBe("/shops/{$s->id}/plugs");
    $page = $this->follow($r);
    expect($page['props']['errors']['_code'])->toBe('password_refused')
        ->and($page['props']['errors']['_form'])->toBe("The plugs refused this account's password.")
        // The re-enter form is for the account the scan used.
        ->and($page['props']['old']['account_id'])->toBe((string) $s->account)
        ->and(json_encode($page))->not->toContain('not-the-plug-password');

    $back = "/shops/{$s->id}/plugs";
    $r = $this->web('PUT', "/accounts/{$s->account}/password", ['password' => Constants::TAPO_PASSWORD, 'back' => $back])
        ->assertStatus(303);
    expect($this->pathOf($r))->toBe($back)
        ->and(session()->getOldInput())->not->toHaveKey('password');
    expect(foundMacs($this->follow(scanForm($this, $s, ''))))->toBe([Constants::PLUG_MAC]);
});

test('register_manually_by_mac_and_ip', function () {
    $s = plugsShop($this);
    $path = "/shops/{$s->id}/plugs";
    expect($this->open($path)['props']['drivers'])->toContain(FakeDriver::DRIVER);

    $fields = ['ip' => Constants::PLUG_IP, 'driver' => FakeDriver::DRIVER, 'account_id' => (string) $s->account, 'machine_id' => ''];
    $r = $this->web('POST', $path, ['mac' => 'not-a-mac'] + $fields)->assertStatus(303);
    expect(session()->getOldInput('mac'))->toBe('not-a-mac');
    $page = $this->follow($r);
    expect($page['component'])->toBe('Plugs')
        ->and($page['props']['errors'])->toHaveKey('mac')
        ->and($page['props']['errors']['_code'])->toBe('invalid');

    $this->web('POST', $path, ['mac' => 'aa:bb:cc:dd:ee:01'] + $fields)->assertStatus(303);
    $devices = $this->open($path)['props']['devices'];
    expect($devices)->toHaveCount(1)
        ->and($devices[0]['mac'])->toBe(Constants::PLUG_MAC)
        ->and($devices[0]['ip'])->toBe(Constants::PLUG_IP)
        ->and($devices[0]['machine_id'])->toBeNull();
});

test('invalid_scan_target_is_a_field_error', function () {
    $s = plugsShop($this);
    foreach (['plug.local', '192.168.1.300', '10.0.0'] as $bad) {
        $r = scanForm($this, $s, $bad)->assertStatus(303);
        expect(session()->getOldInput('target'))->toBe($bad);
        $page = $this->follow($r);
        expect($page['component'])->toBe('Plugs', $bad)
            ->and($page['props']['errors'])->toHaveKey('target')
            ->and($page['props']['old']['target'])->toBe($bad);
    }
    expect($this->lan()->scans())->toBe(0);
});

test('second_concurrent_scan_shows_already_running', function () {
    $s = plugsShop($this);
    $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);
    $this->open("/shops/{$s->id}/plugs");
    $form = ['account_id' => (string) $s->account, 'target' => ''];
    $this->lan()->holdScans(true);
    $first = async(fn () => $this->web('POST', "/shops/{$s->id}/scan", $form));
    $deadline = microtime(true) + 5;
    while ($this->lan()->scansHeld() === 0 && microtime(true) < $deadline) {
        delay(0);
    }
    $second = $this->web('POST', "/shops/{$s->id}/scan", $form);
    expect($this->pathOf($second))->toBe("/shops/{$s->id}/plugs");
    // The browser shows the refusal while the first scan still runs.
    $page = $this->follow($second);
    expect($page['props']['errors']['_code'])->toBe('scan_running')
        ->and($page['props']['errors']['_form'])->toBe('A scan is already running for this shop. Wait for it to finish.');
    $this->lan()->holdScans(false);
    expect($this->pathOf($first->await()))->toBe("/shops/{$s->id}/plugs/scan");
});

test('scan_nothing_found_suggests_one_ip', function () {
    $s = plugsShop($this);
    $page = $this->follow(scanForm($this, $s, ''));
    expect($page['component'])->toBe('Scan')
        ->and(foundMacs($page))->toBe([])
        // The page offers the scan form again (with the hint) from these props.
        ->and(array_column($page['props']['accounts'], 'id'))->toBe([$s->account]);
});

test('scan_results_without_a_scan_go_to_plugs', function () {
    $s = plugsShop($this);
    expect($this->pathOf($this->web('GET', "/shops/{$s->id}/plugs/scan")->assertStatus(303)))->toBe("/shops/{$s->id}/plugs");
});

test('disable_and_enable_a_plug_from_plugs', function () {
    $s = plugsShop($this);
    $this->open("/shops/{$s->id}/plugs");
    $this->web('POST', "/shops/{$s->id}/plugs", [
        'mac' => Constants::PLUG_MAC, 'driver' => FakeDriver::DRIVER, 'account_id' => (string) $s->account,
    ])->assertStatus(303);
    $device = $this->open("/shops/{$s->id}/plugs")['props']['devices'][0];
    expect($device['enabled'])->toBeTrue();

    $r = $this->web('POST', "/plugs/{$device['id']}/disable")->assertStatus(303);
    expect($this->pathOf($r))->toBe("/shops/{$s->id}/plugs");
    $d = $this->follow($r)['props']['devices'][0];
    expect($d['enabled'])->toBeFalse()->and($d['state'])->toBe('disabled');

    $this->web('POST', "/plugs/{$device['id']}/enable")->assertStatus(303);
    expect($this->open("/shops/{$s->id}/plugs")['props']['devices'][0]['enabled'])->toBeTrue();
    $this->web('POST', '/plugs/999/enable')->assertStatus(404);
});
