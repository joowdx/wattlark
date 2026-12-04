<?php

declare(strict_types=1);

use App\Drivers\DriverError;
use App\Drivers\Fake\PlugState;
use Tests\Support\Constants;

// T034: port of crates/wattlark-server/tests/us2_clock_and_key.rs (T043): server stops, host
// sleep, clock jumps (research.md R7) and a lost master key (T050).

test('startup_after_a_5_minute_stop_creates_server_stopped_gaps_for_enabled_devices', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $mac2 = 'AA:BB:CC:DD:EE:02';
    $this->addPlug('192.168.1.51', $mac2);
    $this->scan($f->shop, $f->account);
    $d2 = $this->register($f->shop, $f->account, $mac2, null)->json('id');
    $this->runSecs(3);
    $last = $this->lastReadingMs($f->device);
    // Device 2 was disabled before the stop: nothing was being witnessed for it.
    $this->recStore()->writer()->update('UPDATE devices SET enabled = 0 WHERE id = ?', [$d2]);

    $this->restartAfter(5 * 60_000);
    $started = $this->now();
    $this->runSecs(2);

    $ev = $this->eventsFor($f->device);
    expect($ev)->toHaveCount(1, print_r($ev, true));
    expect($ev[0]->kind)->toBe('gap');
    expect($ev[0]->cause)->toBe('server_stopped');
    expect($ev[0]->startedMs)->toBe($last);
    expect($ev[0]->endedMs)->toBe($started);
    expect($ev[0]->machineId)->toBe($f->machine);
    expect($this->eventsFor($d2))->toBe([], 'disabled device: no gap');
    expect($this->countRows('server_runs'))->toBe(2, 'one row per start');
});

test('quick_restart_records_no_server_stopped_gap', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $this->restartAfter(4_000);
    $this->runSecs(3);
    expect($this->eventsFor($f->device))->toBe([]);
});

test('events_left_open_by_a_stopped_server_close_at_its_last_heartbeat', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(2);
    $last = $this->lastReadingMs($f->device);
    $f->plug->set(fn (PlugState $s) => $s->failure = DriverError::unreachable('no answer'));
    $this->runSecs(12);
    $stoppedAt = $this->now();
    $f->plug->set(fn (PlugState $s) => $s->failure = null);
    $this->restartAfter(60_000);
    $this->runSecs(2);

    $ev = $this->eventsFor($f->device);
    expect($ev)->toHaveCount(2, print_r($ev, true));
    expect($ev[0]->cause)->toBe('plug_unreachable');
    expect($ev[0]->startedMs)->toBe($last);
    expect($ev[0]->endedMs)->toBe($stoppedAt, 'closed at the last heartbeat');
    expect($ev[1]->cause)->toBe('server_stopped');
    expect($ev[1]->startedMs)->toBe($stoppedAt, 'no overlap with the earlier gap');
});

test('host_sleep_records_server_stopped_gaps', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $last = $this->lastReadingMs($f->device);

    $this->clock()->hostSleep(120_000);
    $this->step();
    $woke = $this->lastReadingMs($f->device);
    $this->runSecs(6);

    $ev = $this->eventsFor($f->device);
    expect($ev)->toHaveCount(1, print_r($ev, true));
    expect($ev[0]->cause)->toBe('server_stopped');
    expect($ev[0]->startedMs)->toBe($last);
    expect($ev[0]->endedMs)->toBe($woke);
    expect($this->shopEvents($f->shop, 'clock_adjusted'))->toBe([], 'sleep is not a clock change');
});

test('a_2_minute_wall_clock_jump_creates_clock_adjusted_once_per_shop', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $other = $this->createShop('Second');
    $this->runSecs(3);

    $this->clock()->setWallBy(120_000);
    $this->runSecs(6);
    $this->runSecs(10);

    foreach ([$f->shop, $other] as $shop) {
        $ev = $this->shopEvents($shop, 'clock_adjusted');
        expect($ev)->toHaveCount(1, "shop $shop: ".print_r($ev, true));
        expect($ev[0]->deviceId)->toBeNull();
        expect($ev[0]->endedMs)->toBe($ev[0]->startedMs, 'instant');
        expect($ev[0]->detail)->toContain('120');
    }
    expect(array_filter($this->eventsFor($f->device), fn ($e) => $e->kind === 'gap'))
        ->toBe([], 'a clock change is not a gap');
});

test('small_wall_clock_corrections_are_ignored', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $this->clock()->setWallBy(-30_000);
    $this->runSecs(12);
    expect($this->shopEvents($f->shop, 'clock_adjusted'))->toBe([]);
});

test('missing_master_key_marks_accounts_needs_password_and_keeps_ciphertext', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(3);
    $ctSql = "SELECT hex(password_ct) || hex(password_nonce) AS ct FROM vendor_accounts WHERE id = {$f->account}";
    $ct = fn (): string => $this->recStore()->reader()->selectOne($ctSql)->ct;
    $before = $ct();
    $statusChanges = "SELECT count(*) FROM audit_log WHERE entity = 'account' AND action = 'status_change'
         AND entity_id = {$f->account} AND actor_user_id IS NULL";

    $this->restartAfter(0, function (string $dir): void {
        expect(unlink($dir.'/master.key'))->toBeTrue();
    });
    $calls = $f->plug->calls();
    $this->runSecs(12);

    $accounts = $this->apiGet("/api/shops/{$f->shop}/accounts");
    expect($accounts->json('0.status'))->toBe('needs_password', $accounts->getContent());
    expect($this->scalar($statusChanges))->toBe(1);
    $ev = $this->eventsFor($f->device);
    expect($ev)->toHaveCount(1, print_r($ev, true));
    expect($ev[0]->cause)->toBe('auth_failed');
    expect($ev[0]->endedMs)->toBeNull();
    expect($f->plug->calls())->toBe($calls, 'nothing to log in with');
    expect($ct())->toBe($before, 'ciphertext untouched');

    // Another restart with the same (new) key changes nothing more.
    $this->restart();
    $this->runSecs(2);
    expect($this->scalar($statusChanges))->toBe(1);

    // The owner re-enters the password: recording resumes and the account is ok.
    $r = $this->apiPut("/api/accounts/{$f->account}/password", ['password' => Constants::TAPO_PASSWORD]);
    expect($r->status())->toBe(200, $r->getContent());
    $this->runSecs(2);
    $accounts = $this->apiGet("/api/shops/{$f->shop}/accounts");
    expect($accounts->json('0.status'))->toBe('ok');
    expect($this->scalar($statusChanges))->toBe(2);
    $ev = $this->eventsFor($f->device);
    expect(array_filter($ev, fn ($e) => $e->endedMs === null))->toBe([], print_r($ev, true));
});
