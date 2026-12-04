<?php

declare(strict_types=1);

// T041: the gap state machine (data-model.md State transitions, research.md R2).
// Ported from crates/wattlark-core/tests/gap_tracker.rs.

use App\Domain\Action;
use App\Domain\ActionKind;
use App\Domain\EventKind;
use App\Domain\GapCause;
use App\Domain\GapTracker;
use App\Domain\Sample;

const GT_T0_WALL = 1_700_000_000_000;

function gtOk(int $mono, bool $relayOn, int $onTimeS): Sample
{
    return new Sample($mono, GT_T0_WALL + $mono, $relayOn, $onTimeS);
}

/** A tracker that has seen one good reading at mono 0 with the relay on. */
function gtRecording(): GapTracker
{
    $t = new GapTracker(10_000, 0, GT_T0_WALL);
    expect($t->onOk(gtOk(0, true, 1000)))->toBe([]);

    return $t;
}

test('opens_after_the_shop_threshold_once_per_outage_and_closes_on_recovery', function () {
    $t = gtRecording();
    for ($s = 1; $s <= 10; $s++) {
        expect($t->onFail($s * 1000))->toBeNull("no gap at {$s} s");
    }
    expect($t->onFail(11_000))->toEqual(Action::openGap(GT_T0_WALL))
        ->and($t->gapOpen())->toBeTrue();
    for ($s = 12; $s <= 60; $s++) {
        expect($t->onFail($s * 1000))->toBeNull('single gap per outage');
    }
    expect($t->onOk(gtOk(61_000, true, 1061)))->toEqual([Action::closeGap(GT_T0_WALL + 61_000, null)])
        ->and($t->gapOpen())->toBeFalse();
    // A new outage opens a new gap, starting at the last good reading.
    for ($s = 62; $s <= 71; $s++) {
        expect($t->onFail($s * 1000))->toBeNull();
    }
    expect($t->onFail(72_000))->toEqual(Action::openGap(GT_T0_WALL + 61_000));
});

test('threshold_follows_the_shop_setting', function () {
    $t = gtRecording();
    $t->setThreshold(3_000);
    expect($t->onFail(3_000))->toBeNull()
        ->and($t->onFail(4_000)?->kind)->toBe(ActionKind::OpenGap);
});

test('never_read_device_opens_a_gap_from_poller_start', function () {
    $t = new GapTracker(10_000, 5_000, GT_T0_WALL + 5_000);
    expect($t->onFail(15_000))->toBeNull()
        ->and($t->onFail(15_001))->toEqual(Action::openGap(GT_T0_WALL + 5_000));
});

test('on_time_reset_with_relay_last_on_refines_the_gap_to_plug_restarted', function () {
    $t = gtRecording();
    for ($s = 1; $s <= 60; $s++) {
        $t->onFail($s * 1000);
    }
    $actions = $t->onOk(gtOk(61_000, true, 4));
    expect($actions)->toHaveCount(1)
        ->and($actions[0]->kind)->toBe(ActionKind::CloseGap)
        ->and($actions[0]->detail)->toBeString()
        ->and($actions[0]->atMs)->toBe(GT_T0_WALL + 61_000)
        // Nobody could see the relay while the plug was unreachable.
        ->and($actions[0]->detail)->toContain('cannot be ruled out');
});

test('on_time_shorter_than_the_outage_counts_as_a_restart_even_if_not_backwards', function () {
    $t = new GapTracker(10_000, 0, GT_T0_WALL);
    $t->onOk(gtOk(0, true, 5));
    for ($s = 1; $s <= 60; $s++) {
        $t->onFail($s * 1000);
    }
    // 30 s of on-time after a 61 s outage: it reset during the outage.
    $a = $t->onOk(gtOk(61_000, true, 30));
    expect($a)->toHaveCount(1)
        ->and($a[0]->kind)->toBe(ActionKind::CloseGap)
        ->and($a[0]->detail)->not->toBeNull();
});

test('steady_on_time_across_a_gap_is_not_a_restart', function () {
    $t = gtRecording();
    for ($s = 1; $s <= 60; $s++) {
        $t->onFail($s * 1000);
    }
    // The plug stayed powered (Wi-Fi outage): on-time kept counting.
    expect($t->onOk(gtOk(61_000, true, 1061)))->toEqual([Action::closeGap(GT_T0_WALL + 61_000, null)]);
});

test('relay_toggle_is_relay_off_not_a_restart', function () {
    $t = gtRecording();
    expect($t->onOk(gtOk(1_000, false, 0)))->toEqual([Action::relayOff(GT_T0_WALL + 1_000)])
        ->and($t->relayOffOpen())->toBeTrue()
        ->and($t->onOk(gtOk(2_000, false, 0)))->toBe([], 'one event per off')
        // Back on: on-time restarts from zero, which is expected after a seen switch-off.
        ->and($t->onOk(gtOk(3_000, true, 0)))->toEqual([Action::relayOn(GT_T0_WALL + 3_000)])
        ->and($t->onOk(gtOk(4_000, true, 1)))->toBe([]);
});

test('relay_found_off_at_first_reading_opens_relay_off', function () {
    $t = new GapTracker(10_000, 0, GT_T0_WALL);
    expect($t->onOk(gtOk(0, false, 0)))->toEqual([Action::relayOff(GT_T0_WALL)]);
});

test('recovery_with_the_relay_off_closes_the_gap_and_opens_relay_off', function () {
    $t = gtRecording();
    for ($s = 1; $s <= 20; $s++) {
        $t->onFail($s * 1000);
    }
    expect($t->onOk(gtOk(21_000, false, 0)))->toEqual([
        Action::closeGap(GT_T0_WALL + 21_000, null),
        Action::relayOff(GT_T0_WALL + 21_000),
    ]);
});

test('restart_without_a_gap_is_an_instant_plug_restarted', function () {
    $t = gtRecording();
    $a = $t->onOk(gtOk(1_000, true, 0));
    expect($a)->toHaveCount(1)
        ->and($a[0]->kind)->toBe(ActionKind::Restarted)
        ->and($a[0]->atMs)->toBe(GT_T0_WALL + 1_000)
        ->and($a[0]->detail)->toContain('1000')->toContain('0')
        // And only once.
        ->and($t->onOk(gtOk(2_000, true, 1)))->toBe([]);
});

test('restart_within_the_threshold_after_failed_polls_is_instant_and_admits_doubt', function () {
    $t = gtRecording();
    for ($s = 1; $s <= 4; $s++) {
        expect($t->onFail($s * 1000))->toBeNull();
    }
    $a = $t->onOk(gtOk(5_000, true, 2));
    expect($a)->toHaveCount(1)
        ->and($a[0]->kind)->toBe(ActionKind::Restarted)
        ->and($a[0]->detail)->toContain('cannot be ruled out');
});

test('unknown_on_time_never_reports_a_restart', function () {
    $t = new GapTracker(10_000, 0, GT_T0_WALL);
    $s = fn (int $mono, ?int $on): Sample => new Sample($mono, GT_T0_WALL + $mono, true, $on);
    expect($t->onOk($s(0, 1000)))->toBe([])
        ->and($t->onOk($s(1_000, null)))->toBe([])
        ->and($t->onOk($s(2_000, 0)))->toBe([]);
});

test('kinds_and_causes_match_the_schema', function () {
    expect(EventKind::Gap->value)->toBe('gap')
        ->and(EventKind::RelayOff->value)->toBe('relay_off')
        ->and(EventKind::PlugRestarted->value)->toBe('plug_restarted')
        ->and(EventKind::ClockAdjusted->value)->toBe('clock_adjusted')
        ->and(array_map(fn (GapCause $c) => $c->value, GapCause::cases()))->toBe([
            'server_stopped',
            'server_offline',
            'router_unreachable',
            'plug_unreachable',
            'plug_error',
            'auth_failed',
            'plug_restarted',
        ]);
});
