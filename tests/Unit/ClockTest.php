<?php

declare(strict_types=1);

use App\Clock\FakeClock;
use App\Clock\SystemClock;

use function Amp\async;
use function Amp\delay;

it('starts a fake clock at the given wall time with mono and boot at zero', function () {
    $c = new FakeClock(1_000);
    expect([$c->wallMs(), $c->monoMs(), $c->bootMs()])->toBe([1_000, 0, 0]);
});

it('moves all three clocks on advance', function () {
    $c = new FakeClock(1_000);
    $c->advance(250);
    expect([$c->wallMs(), $c->monoMs(), $c->bootMs()])->toBe([1_250, 250, 250]);
});

it('moves wall and boot but not mono on host sleep', function () {
    $c = new FakeClock(1_000);
    $c->hostSleep(10_000);
    expect([$c->wallMs(), $c->monoMs(), $c->bootMs()])->toBe([11_000, 0, 10_000]);
});

it('moves only wall when the wall clock is set', function () {
    $c = new FakeClock(1_000);
    $c->setWallBy(-500);
    expect([$c->wallMs(), $c->monoMs(), $c->bootMs()])->toBe([500, 0, 0]);
});

it('starts FakeClock::now at the real wall time', function () {
    $before = (new SystemClock)->wallMs();
    $c = FakeClock::now();
    expect($c->wallMs())->toBeGreaterThanOrEqual($before)
        ->and($c->monoMs())->toBe(0)
        ->and($c->bootMs())->toBe(0);
});

it('returns at once from sleepUntil when mono is already at the target', function () {
    $c = new FakeClock(0);
    $c->advance(100);
    $c->sleepUntil(100);
    $c->sleep(0);
    expect($c->monoMs())->toBe(100);
});

it('wakes a fake sleeper only once advance reaches its target', function () {
    $c = new FakeClock(0);
    $woke = async(function () use ($c): int {
        $c->sleep(1_000);

        return $c->monoMs();
    });
    delay(0);
    expect($woke->isComplete())->toBeFalse();

    $c->advance(999);
    delay(0);
    expect($woke->isComplete())->toBeFalse();

    $c->hostSleep(5_000);
    $c->setWallBy(5_000);
    delay(0);
    expect($woke->isComplete())->toBeFalse();

    $c->advance(1);
    expect($woke->await())->toBe(1_000);
});

it('wakes several sleepers in mono order', function () {
    $c = new FakeClock(0);
    $order = [];
    $a = async(function () use ($c, &$order) {
        $c->sleepUntil(200);
        $order[] = 'a';
    });
    $b = async(function () use ($c, &$order) {
        $c->sleepUntil(100);
        $order[] = 'b';
    });
    delay(0);
    $c->advance(150);
    $b->await();
    expect($order)->toBe(['b'])->and($a->isComplete())->toBeFalse();
    $c->advance(50);
    $a->await();
    expect($order)->toBe(['b', 'a']);
});

it('reads positive, non-decreasing system clocks', function () {
    $c = new SystemClock;
    $first = [$c->wallMs(), $c->monoMs(), $c->bootMs()];
    $c->sleep(5);
    $second = [$c->wallMs(), $c->monoMs(), $c->bootMs()];

    expect($first[0])->toBeGreaterThan(1_700_000_000_000)
        ->and($first[1])->toBeGreaterThanOrEqual(0)
        ->and($first[2])->toBeGreaterThan(0)
        ->and($second[0])->toBeGreaterThanOrEqual($first[0])
        ->and($second[1])->toBeGreaterThanOrEqual($first[1] + 5)
        ->and($second[2])->toBeGreaterThanOrEqual($first[2]);
});

it('keeps system boot time at least mono time', function () {
    $c = new SystemClock;
    $c->sleep(2);
    expect($c->bootMs())->toBeGreaterThanOrEqual($c->monoMs());
});
