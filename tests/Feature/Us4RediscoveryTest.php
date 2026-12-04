<?php

declare(strict_types=1);

use App\Audit\CanonicalJson;
use App\Clock\FakeClock;
use App\Drivers\Fake\FakeLan;
use App\Drivers\Fake\PlugState;
use Illuminate\Support\Facades\File;
use Tests\Support\Constants;

// T037: port of crates/wattlark-server/tests/us4_rediscovery.rs (T058): US4 — a plug that changes
// address is found again by its MAC (US4-AS1, US4-AS2, and the "two plugs swap addresses" edge
// case).

const US4_NEW_IP = '192.168.1.77';
const US4_OTHER_IP = '192.168.1.51';
const US4_OTHER_MAC = 'AA:BB:CC:DD:EE:02';

function us4LastIp(int $device): ?string
{
    return test()->recStore()->reader()->selectOne('SELECT last_ip FROM devices WHERE id = ?', [$device])->last_ip;
}

/**
 * `device/address_change` audit entries for a device, oldest first.
 *
 * @return list<array{0: ?int, 1: mixed}>
 */
function us4AddressAudits(int $device): array
{
    $rows = test()->recStore()->reader()->select(
        "SELECT actor_user_id, data FROM audit_log
         WHERE entity = 'device' AND entity_id = ? AND action = 'address_change' ORDER BY seq",
        [$device],
    );

    return array_map(
        fn (object $r): array => [$r->actor_user_id === null ? null : (int) $r->actor_user_id, CanonicalJson::decode($r->data)],
        $rows,
    );
}

function us4ReadingsSince(int $device, int $ms): int
{
    return test()->scalar("SELECT count(*) FROM readings WHERE device_id = $device AND ts_ms > $ms");
}

/** Steps until `$device` has a reading after `$ms`; the seconds it took, or null after `$limit`. */
function us4ResumesWithin(int $device, int $ms, int $limit): ?int
{
    for ($s = 1; $s <= $limit; $s++) {
        test()->step();
        if (us4ReadingsSince($device, $ms) > 0) {
            return $s;
        }
    }

    return null;
}

/**
 * A second plug on the same shop and account, registered to a new machine.
 *
 * @return array{0: int, 1: int} machine, device
 */
function us4SecondPlug(object $f, string $ip, string $mac): array
{
    $t = test();
    $machine = $t->createMachine($f->shop, 'Washer 2');
    $t->addPlug($ip, $mac);
    $r = $t->scan($f->shop, $f->account);
    expect($r->status())->toBe(200, $r->getContent());
    $r = $t->register($f->shop, $f->account, $mac, $machine);
    expect($r->status())->toBe(201, $r->getContent());

    return [$machine, $r->json('id')];
}

test('us4_as1_new_address_found_within_2_minutes', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(5);
    $scans = $this->lan()->scans();

    $this->lan()->movePlug(Constants::PLUG_IP, US4_NEW_IP);
    $moved = $this->now();
    $took = us4ResumesWithin($f->device, $moved, 120);
    expect($took)->not->toBeNull('recording did not resume within 2 minutes');

    expect(us4LastIp($f->device))->toBe(US4_NEW_IP);
    $ev = $this->shopEvents($f->shop, 'address_changed');
    expect($ev)->toHaveCount(1, print_r($ev, true));
    expect($ev[0]->deviceId)->toBe($f->device);
    expect($ev[0]->machineId)->toBe($f->machine);
    expect($ev[0]->endedMs)->toBe($ev[0]->startedMs, 'an instant event');
    expect($ev[0]->detail)->toBe(Constants::PLUG_IP.' → '.US4_NEW_IP);
    $audits = us4AddressAudits($f->device);
    expect($audits)->toHaveCount(1, print_r($audits, true));
    expect($audits[0][0])->toBeNull('the server made the change, not a user');
    expect($audits[0][1]->old)->toBe(Constants::PLUG_IP);
    expect($audits[0][1]->new)->toBe(US4_NEW_IP);
    expect($this->lan()->scans() - $scans)->toBe(1, 'one scan found it');

    // It keeps recording at the new address; the status shows it.
    $this->runSecs(5);
    expect(us4ReadingsSince($f->device, $this->now() - 3500))->toBeGreaterThanOrEqual(3);
    $s = $this->apiGet("/api/shops/{$f->shop}/status");
    expect($s->json('machines.0.ip'))->toBe(US4_NEW_IP, $s->getContent());
    expect($this->shopEvents($f->shop, 'address_changed'))->toHaveCount(1);
});

test('us4_as2_wrong_device_at_address_not_recorded', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(5);

    // Another plug (not registered) now holds the registered plug's address.
    $this->lan()->remove(Constants::PLUG_IP);
    $stranger = $this->addPlug(Constants::PLUG_IP, US4_OTHER_MAC);
    $swapped = $this->now();
    $this->runSecs(70);

    expect($stranger->calls())->toBeGreaterThan(0, 'the poller did talk to it');
    expect(us4ReadingsSince($f->device, $swapped))->toBe(0);
    expect($this->countRows('readings'))->toBe(us4ReadingsSince($f->device, 0));
    $ev = $this->shopEvents($f->shop, 'wrong_device');
    expect($ev)->toHaveCount(1, 'once per episode: '.print_r($ev, true));
    expect($ev[0]->deviceId)->toBe($f->device);
    expect($ev[0]->detail)->toContain(US4_OTHER_MAC);
    expect(us4LastIp($f->device))->toBe(Constants::PLUG_IP);

    // The registered plug turns up elsewhere: the next scan finds it.
    $this->lan()->add(US4_NEW_IP, new PlugState(Constants::PLUG_MAC, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD));
    $back = $this->now();
    expect(us4ResumesWithin($f->device, $back, 120))->not->toBeNull();
    expect(us4LastIp($f->device))->toBe(US4_NEW_IP);
    expect(us4AddressAudits($f->device))->toHaveCount(1);
    expect($this->shopEvents($f->shop, 'wrong_device'))->toHaveCount(1);
});

test('us4_two_plugs_swap_addresses', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    [$machine2, $device2] = us4SecondPlug($f, US4_OTHER_IP, US4_OTHER_MAC);
    $f->plug->set(fn (PlugState $s) => $s->powerW = 500.0);
    $this->lan()->plugAt(US4_OTHER_IP)->set(fn (PlugState $s) => $s->powerW = 7.0);
    $setAt = $this->now();
    $this->runSecs(5);

    // Router reboot: the two plugs trade addresses.
    $this->lan()->movePlug(Constants::PLUG_IP, 'tmp');
    $this->lan()->movePlug(US4_OTHER_IP, Constants::PLUG_IP);
    $this->lan()->movePlug('tmp', US4_OTHER_IP);
    $swapped = $this->now();
    for ($i = 0; $i < 120; $i++) {
        $this->step();
        if (us4ReadingsSince($f->device, $swapped) > 0 && us4ReadingsSince($device2, $swapped) > 0) {
            break;
        }
    }
    $this->runSecs(3);
    expect(us4ReadingsSince($f->device, $swapped))->toBeGreaterThan(0);
    expect(us4ReadingsSince($device2, $swapped))->toBeGreaterThan(0);

    expect(us4LastIp($f->device))->toBe(US4_OTHER_IP);
    expect(us4LastIp($device2))->toBe(Constants::PLUG_IP);
    // Each device's readings come from its own plug, under its own machine.
    $wrong = $this->scalar(
        "SELECT count(*) FROM readings WHERE ts_ms > $setAt
            AND ((device_id = {$f->device} AND power_w != 500.0)
                 OR (device_id = $device2 AND power_w != 7.0))",
    );
    expect($wrong)->toBe(0, 'a reading was stored under the wrong device');
    $offMachine = $this->scalar(
        "SELECT count(*) FROM readings WHERE (device_id = {$f->device} AND machine_id != {$f->machine})
            OR (device_id = $device2 AND machine_id != $machine2)",
    );
    expect($offMachine)->toBe(0);

    $ev = $this->shopEvents($f->shop, 'address_changed');
    expect($ev)->toHaveCount(2, print_r($ev, true));
    $detail = function (int $d) use ($ev): ?string {
        foreach ($ev as $e) {
            if ($e->deviceId === $d) {
                return $e->detail;
            }
        }

        return null;
    };
    expect($detail($f->device))->toBe(Constants::PLUG_IP.' → '.US4_OTHER_IP);
    expect($detail($device2))->toBe(US4_OTHER_IP.' → '.Constants::PLUG_IP);
    expect(us4AddressAudits($f->device))->toHaveCount(1);
    expect(us4AddressAudits($device2))->toHaveCount(1);
});

test('us4_rediscovery_scans_at_most_once_a_minute_per_shop', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    [, $device2] = us4SecondPlug($f, US4_OTHER_IP, US4_OTHER_MAC);
    $this->runSecs(5);
    $scans = $this->lan()->scans();

    // Both plugs vanish for 5 minutes; their pollers share each scan.
    $this->lan()->remove(Constants::PLUG_IP);
    $this->lan()->remove(US4_OTHER_IP);
    $this->runSecs(300);
    $n = $this->lan()->scans() - $scans;
    expect($n)->toBeGreaterThanOrEqual(4, "$n scans in 5 minutes")->toBeLessThanOrEqual(5, "$n scans in 5 minutes");
    expect($this->shopEvents($f->shop, 'address_changed'))->toHaveCount(0);
    expect(us4LastIp($device2))->toBe(US4_OTHER_IP);

    // An unreachable-but-recent failure does not scan at all. (Rust starts a second TestApp:
    // a fresh data dir, clock, LAN and owner.)
    $this->shutdown();
    $old = $this->dataDir;
    $this->dataDir = sys_get_temp_dir().'/wattlark-test-'.bin2hex(random_bytes(6));
    $this->fakeClock = FakeClock::now();
    $this->fakeLan = new FakeLan;
    $this->recDiag = null;
    $this->sessionCookie = null;
    $this->restartApp();
    $this->bindFakes();
    File::deleteDirectory($old);

    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);
    $scans = $this->lan()->scans();
    $this->lan()->remove(Constants::PLUG_IP);
    $this->runSecs(25);
    expect($this->lan()->scans())->toBe($scans, 'no scan before 30 s unreachable');
    expect(us4LastIp($f->device))->toBe(Constants::PLUG_IP);
});

// 001 SC-004: after each address change, recording resumes within 2 minutes with no owner action.
test('sc004_recording_resumes_within_2_minutes_after_each_address_change', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(5);
    $byOwner = "SELECT count(*) FROM audit_log WHERE actor_user_id IS NOT NULL";
    $ownerChanges = $this->scalar($byOwner);

    $ip = Constants::PLUG_IP;
    foreach (['192.168.1.77', '192.168.1.78', '192.168.1.79'] as $next) {
        $this->lan()->movePlug($ip, $next);
        $took = us4ResumesWithin($f->device, $this->now(), 120);
        expect($took)->not->toBeNull("recording did not resume within 2 minutes at {$next}");
        expect(us4LastIp($f->device))->toBe($next);
        $ip = $next;
        $this->runSecs(5);
    }
    expect($this->scalar($byOwner))->toBe($ownerChanges, 'no owner action');
});
