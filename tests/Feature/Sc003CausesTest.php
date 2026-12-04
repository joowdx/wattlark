<?php

declare(strict_types=1);

use App\Drivers\DriverError;
use App\Drivers\Fake\PlugState;
use App\Recorder\NetDiag\Diagnosis;
use App\Store\EventRow;
use Tests\Support\Constants;

// 001 SC-003: a scripted run of each cause in FR-022 (gaps) and FR-023 (other events) records
// that cause, and every interruption longer than 10 seconds appears as a gap. One run per cause,
// each on a fresh shop; the US2 tests check each cause's details.

/** @return list<EventRow> events of `$kind` (and `$cause`, when given) recorded for the shop */
function sc003Events(object $t, object $f, string $kind, ?string $cause): array
{
    $ev = array_merge($t->eventsFor($f->device), $t->shopEvents($f->shop, $kind));
    $seen = [];
    $out = [];
    foreach ($ev as $e) {
        if ($e->kind === $kind && ($cause === null || $e->cause === $cause) && ! isset($seen[$e->id])) {
            $seen[$e->id] = true;
            $out[] = $e;
        }
    }

    return $out;
}

function sc003Unreachable(object $f, int $secs, object $t): void
{
    $f->plug->set(fn (PlugState $s) => $s->failure = DriverError::unreachable('no answer'));
    $t->runSecs($secs);
    $f->plug->set(fn (PlugState $s) => $s->failure = null);
    $t->runSecs(2);
}

test('sc003_each_provoked_cause_is_recorded_as_that_cause', function (string $kind, ?string $cause, Closure $provoke) {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(5);

    $provoke($this, $f);

    $all = array_map(fn (EventRow $e) => "{$e->kind}/{$e->cause}", $this->eventsFor($f->device));
    $ev = sc003Events($this, $f, $kind, $cause);
    expect($ev)->not->toBeEmpty("no {$kind}/{$cause}; recorded: ".json_encode($all));
    if ($kind === 'gap') {
        // Exactly the one gap, of the provoked cause, lasting the whole interruption (> 10 s).
        $gaps = array_values(array_filter($this->eventsFor($f->device), fn (EventRow $e) => $e->kind === 'gap'));
        expect($gaps)->toHaveCount(1, json_encode($all))
            ->and($gaps[0]->cause)->toBe($cause)
            ->and(($gaps[0]->endedMs ?? $this->now()) - $gaps[0]->startedMs)->toBeGreaterThan(10_000);
    }
})->with([
    // FR-022: gap causes.
    'server stopped' => ['gap', 'server_stopped', fn ($t, $f) => [$t->restartAfter(5 * 60_000), $t->runSecs(3)]],
    'server offline' => ['gap', 'server_offline', function ($t, $f) {
        $t->lan()->setReachable(false);
        $t->diag()->setDefault(Diagnosis::serverOffline('no route'));
        $t->runSecs(15);
        $t->lan()->setReachable(true);
        $t->runSecs(2);
    }],
    'router unreachable' => ['gap', 'router_unreachable', function ($t, $f) {
        $t->diag()->setDefault(Diagnosis::routerUnreachable('gateway does not answer'));
        sc003Unreachable($f, 15, $t);
    }],
    'plug unreachable' => ['gap', 'plug_unreachable', fn ($t, $f) => sc003Unreachable($f, 15, $t)],
    'plug error' => ['gap', 'plug_error', function ($t, $f) {
        $t->diag()->setDefault(Diagnosis::plugAnswers('the plug answers ping'));
        $f->plug->set(fn (PlugState $s) => $s->failure = DriverError::protocol('bad reading'));
        $t->runSecs(15);
        $f->plug->set(fn (PlugState $s) => $s->failure = null);
        $t->runSecs(2);
    }],
    'authentication failed' => ['gap', 'auth_failed', function ($t, $f) {
        $f->plug->set(fn (PlugState $s) => $s->password = 'changed-in-the-app-9');
        $t->runSecs(15);
    }],
    'plug restarted (gap)' => ['gap', 'plug_restarted', function ($t, $f) {
        $f->plug->set(fn (PlugState $s) => $s->failure = DriverError::unreachable('no answer'));
        $t->runSecs(60);
        $f->plug->set(function (PlugState $s): void {
            $s->failure = null;
            $s->onTimeS = 3;
        });
        $t->runSecs(3);
    }],

    // FR-023: other events.
    'relay off' => ['relay_off', null, function ($t, $f) {
        $f->plug->set(fn (PlugState $s) => $s->relayOn = false);
        $t->runSecs(5);
        $f->plug->set(fn (PlugState $s) => $s->relayOn = true);
        $t->runSecs(2);
    }],
    'plug restarted (event)' => ['plug_restarted', null, function ($t, $f) {
        $f->plug->set(fn (PlugState $s) => $s->onTimeS = 1);
        $t->runSecs(3);
    }],
    'address changed' => ['address_changed', null, function ($t, $f) {
        $t->lan()->movePlug(Constants::PLUG_IP, '192.168.1.77');
        $t->runSecs(120);
    }],
    'wrong device at address' => ['wrong_device', null, function ($t, $f) {
        $t->lan()->remove(Constants::PLUG_IP);
        $t->addPlug(Constants::PLUG_IP, 'AA:BB:CC:DD:EE:02');
        $t->runSecs(70);
    }],
    'plug disabled' => ['device_disabled', null, function ($t, $f) {
        $t->apiPost("/api/devices/{$f->device}/disable")->assertOk();
        $t->runSecs(2);
    }],
    'plug enabled' => ['device_enabled', null, function ($t, $f) {
        $t->apiPost("/api/devices/{$f->device}/disable")->assertOk();
        $t->runSecs(2);
        $t->apiPost("/api/devices/{$f->device}/enable")->assertOk();
        $t->runSecs(2);
    }],
    'clock adjusted' => ['clock_adjusted', null, function ($t, $f) {
        $t->clock()->setWallBy(120_000);
        $t->runSecs(6);
    }],
]);
