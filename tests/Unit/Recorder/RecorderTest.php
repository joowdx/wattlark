<?php

// Recorder behaviour through RecorderHarness (no Rust inline tests exist for these modules; the
// Rust integration tests that cover them are ported by the contract agents).

use App\Domain\EventKind;
use App\Domain\GapCause;
use App\Domain\Reading;
use App\Drivers\DriverError;
use App\Drivers\Fake\PlugState;
use App\Recorder\LiveSnapshot;
use App\Recorder\Writer;
use App\Store\Devices;
use App\Store\Events;
use App\Store\NewEvent;
use Tests\Support\RecorderHarness;

uses(RecorderHarness::class);

function recReadings(int $device): int
{
    return (int) test()->recStore()->reader()->selectOne('SELECT count(*) AS n FROM readings WHERE device_id = ?', [$device])->n;
}

it('records a reading every second and publishes the live snapshot', function () {
    $f = $this->storePlug();
    $this->runSecs(3);
    expect(recReadings($f->device))->toBeGreaterThanOrEqual(3);
    $first = app(LiveSnapshot::class)->device($f->shop, $f->device);
    expect($first['state'])->toBe('recording')
        ->and($first['machine_id'])->toBe($f->machine);
    $this->step();
    $second = app(LiveSnapshot::class)->device($f->shop, $f->device);
    expect($second['reading_no'])->toBeGreaterThan($first['reading_no']);
});

it('opens a gap after the threshold and closes it when the plug answers', function () {
    $f = $this->storePlug();
    $this->step();
    $f->plug->set(fn (PlugState $s) => $s->failure = DriverError::unreachable('fake: no answer'));
    $this->runSecs(12);
    $gaps = array_values(array_filter($this->eventsFor($f->device), fn ($e) => $e->kind === EventKind::Gap->value));
    expect($gaps)->toHaveCount(1)
        ->and($gaps[0]->cause)->toBe(GapCause::PlugUnreachable->value)
        ->and($gaps[0]->endedMs)->toBeNull();
    expect(app(LiveSnapshot::class)->device($f->shop, $f->device)['state'])->toBe('gap');

    $f->plug->set(fn (PlugState $s) => $s->failure = null);
    $this->runSecs(2);
    $gap = array_values(array_filter($this->eventsFor($f->device), fn ($e) => $e->kind === EventKind::Gap->value))[0];
    expect($gap->endedMs)->not->toBeNull();
    expect(app(LiveSnapshot::class)->device($f->shop, $f->device)['state'])->toBe('recording');
});

it('stops the poller of a device disabled in the database', function () {
    $f = $this->storePlug();
    $this->runSecs(2);
    $now = $this->recClock()->wallMs();
    $this->recStore()->transaction(function ($db) use ($f, $now) {
        Devices::setEnabled($db, $f->device, false);
        Events::insert($db, new NewEvent($f->shop, $f->device, $f->machine, EventKind::DeviceDisabled->value, null, $now, $now, 'disabled'));
    });
    $this->settle();
    expect($this->recorder()->supervisor()->running())->toBe([]);
    $snap = app(LiveSnapshot::class)->device($f->shop, $f->device);
    expect($snap['state'])->toBe('disabled')->and($snap['since_ms'])->toBe($now);
    $calls = $f->plug->calls();
    $this->runSecs(3);
    expect($f->plug->calls())->toBe($calls);
});

it('records a server_stopped gap for the time the recorder was down', function () {
    $f = $this->storePlug();
    $this->runSecs(2);
    $this->restartAfter(120_000);
    $this->step();
    $gaps = array_values(array_filter(
        $this->eventsFor($f->device),
        fn ($e) => $e->kind === EventKind::Gap->value && $e->cause === GapCause::ServerStopped->value,
    ));
    expect($gaps)->toHaveCount(1)
        ->and($gaps[0]->endedMs - $gaps[0]->startedMs)->toBeGreaterThanOrEqual(120_000);
});

it('records a clock_adjusted event when the wall clock jumps', function () {
    $f = $this->storePlug();
    $this->runSecs(2);
    $this->recClock()->setWallBy(120_000);
    $this->runSecs(6);
    $events = $this->shopEvents($f->shop, EventKind::ClockAdjusted->value);
    expect($events)->toHaveCount(1)
        ->and($events[0]->detail)->toContain('wall clock moved by +120 s');
});

it('retries a failed batch row by row', function () {
    $f = $this->storePlug();
    $w = new Writer($this->recStore(), 1000);
    $ts = $this->recClock()->wallMs() - 10_000;
    $w->reading($f->device, $f->shop, new Reading($ts, 5.0, 230.0, 0.02, true, null));
    $w->reading($f->device, $f->shop, new Reading($ts, 6.0, 230.0, 0.02, true, null));
    $w->reading($f->device, $f->shop, new Reading($ts + 1000, 7.0, 230.0, 0.02, true, null));
    $w->flush();
    $rows = $this->recStore()->reader()->select('SELECT power_w FROM readings WHERE device_id = ? ORDER BY ts_ms', [$f->device]);
    expect(array_map(fn ($r) => (float) $r->power_w, $rows))->toBe([5.0, 7.0]);
});
