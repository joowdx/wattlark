<?php

declare(strict_types=1);

// T085: crates/wattlark-server/tests/ui_us3_manage.rs on the Inertia screens. The Rust tests read
// the rendered rows; here the same facts come from the page props. A refused form is a 303 back
// with `errors` and `_code` (the 005 page answered 400, 409 or 503), and a refusal of one machine's
// row names it in `errors._machine`.

use App\Actions\VerifyAudit;
use App\Drivers\Fake\PlugState;
use App\Support\Labels;
use Illuminate\Support\Facades\Cache;
use Tests\Support\Constants;

/** The last `$n` audit entries, newest first, as `entity/action`. */
function lastAudit(object $t, int $n): array
{
    return array_map(
        fn (object $r): string => "{$r->entity}/{$r->action}",
        app(App\Store\Store::class)->reader()->select('SELECT entity, action FROM audit_log ORDER BY seq DESC LIMIT ?', [$n]),
    );
}

function machineRow(array $page, int $id): ?array
{
    return collect($page['props']['machines'])->firstWhere('id', $id);
}

test('as3_1_rename_deactivate_and_reactivate_machine', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);
    $list = "/shops/{$f->shop}/machines";

    $page = $this->open($list);
    expect($page['component'])->toBe('Machines')
        ->and(machineRow($page, $f->machine))->toMatchArray(['name' => 'Washer 1', 'active' => true, 'device_id' => $f->device]);

    $r = $this->web('PATCH', "/machines/{$f->machine}", ['name' => 'Washer A', 'active' => '1']);
    expect($this->pathOf($r))->toBe($list);
    expect(machineRow($this->follow($r), $f->machine)['name'])->toBe('Washer A');
    $status = $this->open("/shops/{$f->shop}/status");
    expect(collect($status['props']['machines'])->firstWhere('id', $f->machine)['name'])->toBe('Washer A');

    // Marked not in use: shown as such in the list, gone from the status screen.
    $page = $this->follow($this->web('PATCH', "/machines/{$f->machine}", ['name' => 'Washer A', 'active' => '0']));
    expect(machineRow($page, $f->machine)['active'])->toBeFalse();
    $status = $this->open("/shops/{$f->shop}/status");
    expect(array_column($status['props']['machines'], 'id'))->not->toContain($f->machine);

    $page = $this->follow($this->web('PATCH', "/machines/{$f->machine}", ['name' => 'Washer A', 'active' => '1']));
    expect(machineRow($page, $f->machine)['active'])->toBeTrue();
    $status = $this->open("/shops/{$f->shop}/status");
    expect(array_column($status['props']['machines'], 'id'))->toContain($f->machine)
        ->and(lastAudit($this, 3))->toBe(['machine/update', 'machine/update', 'machine/update']);
});

test('as3_2_move_plug_with_confirm_two_audit_entries', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $b = $this->createMachine($f->shop, 'Washer 2');

    // Machine B's plug picker names the machine holding each plug, for the confirm step.
    $page = $this->open("/shops/{$f->shop}/machines");
    $plug = collect($page['props']['devices'])->firstWhere('id', $f->device);
    expect($plug['mac'])->toBe(Constants::PLUG_MAC)
        ->and($plug['machine_id'])->toBe($f->machine)
        ->and(machineRow($page, $f->machine)['name'])->toBe('Washer 1')
        ->and(machineRow($page, $b)['name'])->toBe('Washer 2');

    // Confirmed in the browser: `move=1`.
    $before = $this->countRows('audit_log');
    $page = $this->follow($this->web('PUT', "/machines/{$b}/plug", ['device_id' => (string) $f->device, 'move' => '1']));
    expect($page['props']['errors'] ?? [])->toBe([])
        ->and(machineRow($page, $b)['device_id'])->toBe($f->device)
        ->and(machineRow($page, $f->machine)['device_id'])->toBeNull()
        ->and($this->countRows('audit_log'))->toBe($before + 2)
        ->and(lastAudit($this, 2))->toBe(['assignment/assign', 'assignment/unassign']);
});

test('as3_3_assign_held_plug_without_move_names_holder', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $b = $this->createMachine($f->shop, 'Washer 2');
    $before = $this->countRows('audit_log');
    $this->open("/shops/{$f->shop}/machines");

    // A stale page or no script: no `move`, so the assignment is refused and the row says who holds it.
    $r = $this->web('PUT', "/machines/{$b}/plug", ['device_id' => (string) $f->device, 'move' => '0']);
    $page = $this->follow($r);
    expect($page['props']['errors']['_code'])->toBe('device_assigned_elsewhere')
        ->and($page['props']['errors']['_machine'])->toBe((string) $b)
        ->and($page['props']['errors']['device_id'])->toContain('Washer 1')
        ->and(machineRow($page, $f->machine)['device_id'])->toBe($f->device)
        ->and($this->countRows('audit_log'))->toBe($before);

    // Taking a plug off: the empty choice.
    $page = $this->follow($this->web('PUT', "/machines/{$f->machine}/plug", ['device_id' => '', 'move' => '0']));
    expect(machineRow($page, $f->machine)['device_id'])->toBeNull();
});

test('as3_4_disable_plug_shows_disabled_not_fault', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);
    $this->open("/shops/{$f->shop}/plugs");

    $page = $this->follow($this->web('POST', "/plugs/{$f->device}/disable"));
    $row = collect($page['props']['devices'])->firstWhere('id', $f->device);
    expect($row['enabled'])->toBeFalse();

    // It stops recording, and the status screen says disabled, not a fault.
    $this->runSecs(1);
    $last = $this->lastReadingMs($f->device);
    $this->runSecs(15);
    expect($this->lastReadingMs($f->device))->toBe($last);
    $status = $this->open("/shops/{$f->shop}/status");
    $d = collect($status['props']['machines'])->firstWhere('id', $f->machine)['device'];
    expect($d['enabled'])->toBeFalse()
        ->and($d['state'])->toBe('disabled')
        ->and($d['gap_cause'])->toBeNull();

    $page = $this->follow($this->web('POST', "/plugs/{$f->device}/enable"));
    expect(collect($page['props']['devices'])->firstWhere('id', $f->device)['enabled'])->toBeTrue();
    $this->runSecs(3);
    expect($this->lastReadingMs($f->device))->toBeGreaterThan($last)
        ->and(lastAudit($this, 2))->toBe(['device/enable', 'device/disable']);
});

test('as3_5_reenter_password_updates_status_and_time', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);
    $newPassword = 'changed-in-the-app-9';
    $f->plug->set(fn (PlugState $p) => $p->password = $newPassword);
    $this->runSecs(15);
    $path = "/shops/{$f->shop}/accounts";

    $page = $this->open($path);
    expect($page['component'])->toBe('Accounts');
    $row = collect($page['props']['accounts'])->firstWhere('id', $f->account);
    expect($row['status'])->toBe('needs_password')
        ->and(Labels::shared()['account_status']['needs_password'])->toBe('Password needs re-entry');
    $stalled = $this->lastReadingMs($f->device);

    $r = $this->web('PUT', "/accounts/{$f->account}/password", ['password' => $newPassword]);
    expect($this->pathOf($r))->toBe($path);
    $page = $this->follow($r);
    $row = collect($page['props']['accounts'])->firstWhere('id', $f->account);
    expect($row['password_set_ms'])->toBe($this->now())
        ->and(json_encode($page))->not->toContain($newPassword);

    // The status follows the plugs' verdict: OK once they accept it, and they resume recording.
    $this->runSecs(65);
    expect($this->lastReadingMs($f->device))->toBeGreaterThan($stalled);
    $row = collect($this->open($path)['props']['accounts'])->firstWhere('id', $f->account);
    expect($row['login'])->toBe(Constants::TAPO_LOGIN)
        ->and($row['status'])->toBe('ok');
});

test('as3_6_settings_invalid_values_refused_beside_field', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $path = "/shops/{$shop}/settings";

    $page = $this->open($path);
    expect($page['component'])->toBe('Shops/Settings')
        ->and($page['props']['currentShop'])->toMatchArray(['name' => 'Main', 'time_zone' => 'Asia/Manila', 'gap_threshold_s' => 10])
        ->and($page['props']['time_zones'])->toContain('Europe/Berlin');

    $save = fn (array $form) => $this->web('PATCH', "/shops/{$shop}", $form);
    $r = $save(['name' => 'Main', 'time_zone' => 'Asia/Manila', 'gap_threshold_s' => '2']);
    expect($this->pathOf($r))->toBe($path)
        ->and(session()->getOldInput('gap_threshold_s'))->toBe('2');
    $page = $this->follow($r);
    expect($page['props']['errors']['gap_threshold_s'])->toContain('5–300')
        ->and($page['props']['old']['gap_threshold_s'])->toBe('2');

    $page = $this->follow($save(['name' => 'Main', 'time_zone' => 'Mars/Olympus', 'gap_threshold_s' => '10']));
    expect($page['props']['errors'])->toHaveKey('time_zone');

    // Not a number: refused by the page itself.
    $page = $this->follow($save(['name' => 'Main', 'time_zone' => 'Asia/Manila', 'gap_threshold_s' => 'ten']));
    expect($page['props']['errors'])->toHaveKey('gap_threshold_s');

    $page = $this->follow($save(['name' => 'Main Street', 'time_zone' => 'Europe/Berlin', 'gap_threshold_s' => '30']));
    expect($page['props']['errors'] ?? [])->toBe([])
        ->and($page['props']['currentShop'])->toMatchArray(['name' => 'Main Street', 'time_zone' => 'Europe/Berlin', 'gap_threshold_s' => 30])
        ->and(lastAudit($this, 1))->toBe(['shop/update']);
});

test('changes_refused_when_history_broken_shows_reason', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    Cache::put(VerifyAudit::CACHE_KEY, false);
    $before = $this->countRows('audit_log');
    $this->open("/shops/{$f->shop}/machines");

    foreach ([
        ['PATCH', "/machines/{$f->machine}", ['name' => 'Renamed', 'active' => '1']],
        ['PATCH', "/shops/{$f->shop}", ['name' => 'Renamed', 'time_zone' => 'Asia/Manila', 'gap_threshold_s' => '10']],
        ['POST', "/plugs/{$f->device}/disable", []],
    ] as [$method, $path, $form]) {
        $errors = $this->follow($this->web($method, $path, $form))['props']['errors'];
        expect($errors['_code'])->toBe('audit_broken')
            ->and($errors['_form'])->toContain('change history failed verification');
    }
    expect($this->countRows('audit_log'))->toBe($before);
});

test('as1_4_machines_add_one_and_refuse_a_taken_name', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $path = "/shops/{$shop}/machines";
    $page = $this->open($path);
    expect($page['props']['kinds'])->toBe(['washer', 'dryer'])
        ->and($page['props']['machines'])->toBe([]);

    $page = $this->follow($this->web('POST', $path, ['name' => 'Dryer 1', 'kind' => 'dryer']));
    expect($page['props']['machines'][0])->toMatchArray(['name' => 'Dryer 1', 'kind' => 'dryer', 'active' => true]);

    $page = $this->follow($this->web('POST', $path, ['name' => 'Dryer 1', 'kind' => 'dryer']));
    expect($page['props']['errors']['_code'])->toBe('name_taken')
        ->and($page['props']['old'])->toMatchArray(['name' => 'Dryer 1', 'kind' => 'dryer'])
        ->and($page['props']['machines'])->toHaveCount(1);
});

test('as1_5_accounts_add_one_and_never_show_its_password', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');
    $path = "/shops/{$shop}/accounts";
    expect($this->open($path)['props']['vendors'])->toBe(['tplink']);

    $form = ['vendor' => 'tplink', 'login' => Constants::TAPO_LOGIN, 'password' => Constants::TAPO_PASSWORD];
    $page = $this->follow($this->web('POST', $path, $form));
    expect($page['props']['accounts'][0])->toMatchArray(['login' => Constants::TAPO_LOGIN, 'status' => 'ok'])
        ->and(json_encode($page))->not->toContain(Constants::TAPO_PASSWORD);

    $r = $this->web('POST', $path, $form);
    expect(session()->getOldInput('password'))->toBeNull();
    $page = $this->follow($r);
    expect($page['props']['errors']['_code'])->toBe('login_taken')
        ->and(json_encode($page))->not->toContain(Constants::TAPO_PASSWORD);
});

test('manage_pages_of_an_unknown_shop_or_machine_are_not_found', function () {
    $this->withOwner();
    foreach (['/shops/999/machines', '/shops/999/accounts', '/shops/999/settings'] as $path) {
        $this->web('GET', $path)->assertStatus(404);
    }
    $this->web('PATCH', '/machines/999', ['name' => 'X', 'active' => '1'])->assertStatus(404);
});
