<?php

declare(strict_types=1);

use App\Drivers\Credentials;
use App\Drivers\DeviceInfo;
use App\Drivers\DiscoveredPlug;
use App\Drivers\DriverConfig;
use App\Drivers\DriverError;
use App\Drivers\DriverErrorKind;
use App\Drivers\DriverSpec;
use App\Drivers\Fake\FakeDiscoverer;
use App\Drivers\Fake\FakeDriver;
use App\Drivers\Fake\FakeLan;
use App\Drivers\Fake\PlugState;
use App\Drivers\Reading;
use App\Drivers\Registry;

use function Amp\async;
use function Amp\delay;

const FAKE_TEST_MAC_A = 'aa:bb:cc:dd:ee:01';
const FAKE_TEST_MAC_B = 'aa:bb:cc:dd:ee:02';

function fakeTestCreds(string $login = 'me@example.com', string $password = 'pw'): Credentials
{
    return new Credentials($login, $password);
}

function fakeTestPlugState(string $mac = FAKE_TEST_MAC_A): PlugState
{
    return new PlugState($mac, 'me@example.com', 'pw');
}

function fakeTestDriver(FakeLan $lan, string $ip, ?Credentials $c = null): FakeDriver
{
    $driver = $lan->registry()->create(FakeDriver::DRIVER, new DriverConfig($ip, $c ?? fakeTestCreds(), 5_000));
    assert($driver instanceof FakeDriver);

    return $driver;
}

function fakeTestError(callable $f): DriverError
{
    try {
        $f();
    } catch (DriverError $e) {
        return $e;
    }
    throw new RuntimeException('expected a DriverError');
}

it('reads the default plug state', function () {
    $lan = new FakeLan;
    $lan->add('10.0.0.5', fakeTestPlugState());
    $d = fakeTestDriver($lan, '10.0.0.5');

    expect($d->info())->toEqual(new DeviceInfo('AA:BB:CC:DD:EE:01', 'P110M', true, 1000))
        ->and($d->read())->toEqual(new Reading(2.0, 230.0, 0.01));
});

it('reads zero power and current with the relay off, keeping voltage', function () {
    $lan = new FakeLan;
    $plug = $lan->add('10.0.0.5', fakeTestPlugState());
    $plug->set(function (PlugState $s) {
        $s->relayOn = false;
        $s->powerW = 50.0;
        $s->currentA = 0.3;
    });
    $d = fakeTestDriver($lan, '10.0.0.5');

    expect($d->read())->toEqual(new Reading(0.0, 230.0, 0.0))
        ->and($d->info()->relayOn)->toBeFalse();
});

it('reflects live state changes and counts every poll', function () {
    $lan = new FakeLan;
    $plug = $lan->add('10.0.0.5', fakeTestPlugState());
    $d = fakeTestDriver($lan, '10.0.0.5');
    $d->read();
    $plug->state()->powerW = 1_700.0;
    $plug->state()->voltageV = null;

    expect($d->read())->toEqual(new Reading(1_700.0, null, 0.01))
        ->and($plug->calls())->toBe(2);
});

it('normalises the MAC like wattlark_core::Mac and rejects a bad one', function () {
    expect((new PlugState('aabbccddeeff', 'l', 'p'))->mac)->toBe('AA:BB:CC:DD:EE:FF')
        ->and((new PlugState(' AA-bb-CC-dd-EE-ff ', 'l', 'p'))->mac)->toBe('AA:BB:CC:DD:EE:FF')
        ->and(fn () => new PlugState('aa:bb:cc:dd:ee', 'l', 'p'))->toThrow(InvalidArgumentException::class)
        ->and(fn () => new PlugState('aa:bb-cc:dd:ee:ff', 'l', 'p'))->toThrow(InvalidArgumentException::class)
        ->and(fn () => new PlugState('gg:bb:cc:dd:ee:ff', 'l', 'p'))->toThrow(InvalidArgumentException::class);
});

it('is unreachable when nothing answers at the IP or the LAN is down', function () {
    $lan = new FakeLan;
    $plug = $lan->add('10.0.0.5', fakeTestPlugState());

    $e = fakeTestError(fn () => fakeTestDriver($lan, '10.0.0.9')->info());
    expect($e->kind)->toBe(DriverErrorKind::Unreachable)
        ->and($e->detail)->toBe('no answer from 10.0.0.9')
        ->and($e->getMessage())->toBe('unreachable: no answer from 10.0.0.9');

    $lan->setReachable(false);
    expect(fakeTestError(fn () => fakeTestDriver($lan, '10.0.0.5')->read())->kind)->toBe(DriverErrorKind::Unreachable)
        ->and($lan->plugAt('10.0.0.5'))->toBeNull()
        ->and($plug->calls())->toBe(0);

    $lan->setReachable(true);
    expect($lan->plugAt('10.0.0.5'))->toBe($plug);
});

it('rejects wrong credentials with Auth and still counts the call', function () {
    $lan = new FakeLan;
    $plug = $lan->add('10.0.0.5', fakeTestPlugState());

    $e = fakeTestError(fn () => fakeTestDriver($lan, '10.0.0.5', fakeTestCreds(password: 'nope'))->info());
    expect($e->kind)->toBe(DriverErrorKind::Auth)
        ->and($e->getMessage())->toBe('authentication failed')
        ->and(fakeTestError(fn () => fakeTestDriver($lan, '10.0.0.5', fakeTestCreds(login: 'other'))->read())->kind)->toBe(DriverErrorKind::Auth)
        ->and($plug->calls())->toBe(2);
});

it('fails with the scripted error before checking credentials', function () {
    $lan = new FakeLan;
    $plug = $lan->add('10.0.0.5', fakeTestPlugState());
    $plug->set(fn (PlugState $s) => $s->failure = DriverError::timeout());

    $e = fakeTestError(fn () => fakeTestDriver($lan, '10.0.0.5', fakeTestCreds(password: 'nope'))->read());
    expect($e->kind)->toBe(DriverErrorKind::Timeout)
        ->and($e->getMessage())->toBe('timed out')
        ->and($e)->not->toBe($plug->state()->failure)
        ->and($e->equals(DriverError::timeout()))->toBeTrue();

    $plug->state()->failure = DriverError::protocol('bad frame');
    expect(fakeTestError(fn () => fakeTestDriver($lan, '10.0.0.5')->info())->getMessage())->toBe('protocol error: bad frame')
        ->and($plug->calls())->toBe(2);

    $plug->state()->failure = null;
    expect(fakeTestDriver($lan, '10.0.0.5')->info()->mac)->toBe('AA:BB:CC:DD:EE:01')
        ->and($plug->calls())->toBe(3);
});

it('follows a plug that moved and loses one that was removed', function () {
    $lan = new FakeLan;
    $plug = $lan->add('10.0.0.5', fakeTestPlugState());
    $old = fakeTestDriver($lan, '10.0.0.5');
    $lan->movePlug('10.0.0.5', '10.0.0.6');

    expect(fakeTestError(fn () => $old->info())->kind)->toBe(DriverErrorKind::Unreachable)
        ->and(fakeTestDriver($lan, '10.0.0.6')->info()->mac)->toBe('AA:BB:CC:DD:EE:01');

    $lan->movePlug('10.0.0.99', '10.0.0.5');
    expect($lan->plugAt('10.0.0.5'))->toBeNull()
        ->and($lan->remove('10.0.0.6'))->toBe($plug)
        ->and($lan->remove('10.0.0.6'))->toBeNull()
        ->and($lan->plugAt('10.0.0.6'))->toBeNull();
});

it('discovers every plug on the subnet by broadcast, skipping those beyond it', function () {
    $lan = new FakeLan;
    $lan->add('10.0.0.6', fakeTestPlugState(FAKE_TEST_MAC_B));
    $lan->add('10.0.0.5', fakeTestPlugState(FAKE_TEST_MAC_A));
    $lan->add('10.0.1.7', fakeTestPlugState('aa:bb:cc:dd:ee:03'));
    $lan->beyondBroadcast('10.0.1.7');
    $d = $lan->registry()->discoverer(FakeDriver::DRIVER);

    expect($d->discover('10.0.0.255', fakeTestCreds(), 5_000))->toEqual([
        new DiscoveredPlug('AA:BB:CC:DD:EE:01', '10.0.0.5', 'P110M'),
        new DiscoveredPlug('AA:BB:CC:DD:EE:02', '10.0.0.6', 'P110M'),
    ])
        ->and($d->discover('10.0.1.7', fakeTestCreds(), 5_000))->toEqual([
            new DiscoveredPlug('AA:BB:CC:DD:EE:03', '10.0.1.7', 'P110M'),
        ])
        ->and($d->discover('10.0.0.6', fakeTestCreds(), 5_000))->toEqual([
            new DiscoveredPlug('AA:BB:CC:DD:EE:02', '10.0.0.6', 'P110M'),
        ])
        ->and($d->discover('10.0.0.9', fakeTestCreds(), 5_000))->toBe([])
        ->and($lan->scans())->toBe(4)
        ->and($lan->scansHeld())->toBe(0);
});

it('returns only the plugs that accept the credentials, Auth when every one refuses', function () {
    $lan = new FakeLan;
    $lan->add('10.0.0.5', fakeTestPlugState(FAKE_TEST_MAC_A));
    $lan->add('10.0.0.6', new PlugState(FAKE_TEST_MAC_B, 'someone@else', 'pw'));
    $d = new FakeDiscoverer($lan);

    expect($d->discover('10.0.0.255', fakeTestCreds(), 5_000))->toEqual([
        new DiscoveredPlug('AA:BB:CC:DD:EE:01', '10.0.0.5', 'P110M'),
    ])
        ->and(fakeTestError(fn () => $d->discover('10.0.0.255', fakeTestCreds(password: 'nope'), 5_000))->kind)->toBe(DriverErrorKind::Auth)
        ->and(fakeTestError(fn () => $d->discover('10.0.0.6', fakeTestCreds(), 5_000))->kind)->toBe(DriverErrorKind::Auth);
});

it('finds nothing while the LAN is down', function () {
    $lan = new FakeLan;
    $lan->add('10.0.0.5', fakeTestPlugState());
    $lan->setReachable(false);

    expect((new FakeDiscoverer($lan))->discover('10.0.0.255', fakeTestCreds(password: 'nope'), 5_000))->toBe([])
        ->and($lan->scans())->toBe(1);
});

it('holds scans until the hold is released', function () {
    $lan = new FakeLan;
    $lan->add('10.0.0.5', fakeTestPlugState());
    $d = new FakeDiscoverer($lan);
    $lan->holdScans(true);

    $first = async(fn () => $d->discover('10.0.0.255', fakeTestCreds(), 5_000));
    $second = async(fn () => $d->discover('10.0.0.5', fakeTestCreds(), 5_000));
    delay(0.01);

    expect($first->isComplete())->toBeFalse()
        ->and($second->isComplete())->toBeFalse()
        ->and($lan->scans())->toBe(2)
        ->and($lan->scansHeld())->toBe(2);

    $lan->holdScans(false);
    expect($first->await())->toHaveCount(1)
        ->and($second->await())->toHaveCount(1)
        ->and($lan->scansHeld())->toBe(0);

    // Without a hold a scan does not wait.
    expect($d->discover('10.0.0.5', fakeTestCreds(), 5_000))->toHaveCount(1)
        ->and($lan->scans())->toBe(3);
});

it('registers the fake driver and discoverer on a registry', function () {
    $lan = new FakeLan;
    $r = new Registry;
    $lan->register($r);

    $spec = $r->spec('fake.plug');
    expect(FakeDriver::DRIVER)->toBe('fake.plug')
        ->and($r->isSupported('fake.plug'))->toBeTrue()
        ->and($r->isSupported('tapo.p110m'))->toBeFalse()
        ->and($spec->vendor)->toBe('tplink')
        ->and($spec->models)->toBe(['P110M'])
        ->and($r->drivers())->toBe([$spec])
        ->and($r->create('fake.plug', new DriverConfig('10.0.0.5', fakeTestCreds(), 1_000)))->toBeInstanceOf(FakeDriver::class)
        ->and($r->create('nope', new DriverConfig('10.0.0.5', fakeTestCreds(), 1_000)))->toBeNull()
        ->and($r->spec('nope'))->toBeNull()
        ->and($r->discoverer('fake.plug'))->toBeInstanceOf(FakeDiscoverer::class)
        ->and($r->discoverer('nope'))->toBeNull()
        ->and($r->vendorDiscoverer('tplink'))->toBe($r->discoverer('fake.plug'))
        ->and($r->vendorDiscoverer('other'))->toBeNull();
});

it('maps a discovered model to its driver case-insensitively, per vendor', function () {
    $r = (new FakeLan)->registry();

    expect($r->driverForModel('tplink', 'P110M'))->toBe('fake.plug')
        ->and($r->driverForModel('tplink', 'p110m'))->toBe('fake.plug')
        ->and($r->driverForModel('tplink', 'P115'))->toBeNull()
        ->and($r->driverForModel('other', 'P110M'))->toBeNull()
        ->and(array_map(fn ($s) => $s->id, Registry::withDefaults()->drivers()))->toBe(['tapo.p110m']);
});

it('keeps drivers in id order and lets a later spec replace one with the same id', function () {
    $r = (new FakeLan)->registry();
    $factory = fn (DriverConfig $c) => throw new LogicException('unused');
    $r->register(new DriverSpec('a.first', 'x', ['M'], $factory));
    $r->register(new DriverSpec('z.last', 'x', ['M'], $factory));
    $r->register(new DriverSpec('z.last', 'y', ['N'], $factory));

    expect(array_map(fn ($s) => $s->id, $r->drivers()))->toBe(['a.first', 'fake.plug', 'z.last'])
        ->and($r->spec('z.last')->vendor)->toBe('y')
        ->and($r->driverForModel('x', 'm'))->toBe('a.first');
});

it('hides the password from dumps', function () {
    $c = fakeTestCreds(password: 'hunter2');
    expect(print_r($c, true))->not->toContain('hunter2')
        ->and($c->exposePassword())->toBe('hunter2');
});
