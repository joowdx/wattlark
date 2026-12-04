<?php

use Amp\Cancellation;
use App\Drivers\Credentials;
use App\Drivers\DriverConfig;
use App\Drivers\DriverError;
use App\Drivers\DriverErrorKind;
use App\Drivers\Registry;
use App\Drivers\Tapo\TapoDiscoverer;
use App\Drivers\Tapo\TapoError;
use App\Drivers\Tapo\TapoP110Driver;
use App\Drivers\Tapo\TapoTransport;
use Tests\Support\Constants;
use Tests\Unit\Tapo\FakeKlapPlug;
use Tests\Unit\Tapo\FakeTpapPlug;

require_once __DIR__.'/helpers.php';

function tapoConfig(string $ip, int $timeoutMs = 3000): DriverConfig
{
    return new DriverConfig($ip, new Credentials(Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD), $timeoutMs);
}

/** A transport that replays a script: each step is a result array or a TapoError to throw. */
final class ScriptedTransport implements TapoTransport
{
    public int $connects = 0;

    /** @param list<array<string, mixed>|TapoError> $steps */
    public function __construct(private ?TapoError $connectError, private array $steps) {}

    public function connect(Cancellation $cancellation): void
    {
        $this->connects++;
        if ($this->connectError !== null) {
            throw $this->connectError;
        }
    }

    public function request(string $method, Cancellation $cancellation): array
    {
        $step = array_shift($this->steps) ?? throw new LogicException("no step left for $method");
        if ($step instanceof TapoError) {
            throw $step;
        }

        return $step;
    }
}

function scriptedDriver(?TapoError $connectError, array $steps, ?int &$built = null): TapoP110Driver
{
    $built = 0;

    return new TapoP110Driver(tapoConfig(Constants::PLUG_IP), function () use ($connectError, $steps, &$built) {
        $built++;

        return new ScriptedTransport($connectError, $steps);
    });
}

function infoResult(): array
{
    return json_decode(klapVectors()['klap']['exchanges'][0]['response_plain'], true)['result'];
}

dataset('rust error mapping', [
    'Unauthorized FORBIDDEN (handshake1 403)' => [fn () => TapoError::forbidden(), DriverErrorKind::Auth, null],
    'Unauthorized HASH_MISMATCH' => [fn () => TapoError::hashMismatch(), DriverErrorKind::Auth, null],
    'Unauthorized SESSION_TIMEOUT (request 401/403)' => [fn () => TapoError::sessionExpired('SESSION_TIMEOUT'), DriverErrorKind::Auth, null],
    'Unauthorized LOGIN (-1501)' => [fn () => TapoError::fromErrorCode(-1501), DriverErrorKind::Auth, null],
    'Unauthorized TPAP_AUTH_ATTEMPTS_LIMIT (-2101)' => [fn () => TapoError::fromErrorCode(-2101), DriverErrorKind::Auth, null],
    'DeviceError 1111' => [fn () => TapoError::fromErrorCode(1111), DriverErrorKind::Auth, null],
    'DeviceError 1100' => [fn () => TapoError::fromErrorCode(1100), DriverErrorKind::Auth, null],
    'DeviceError 1003' => [fn () => TapoError::fromErrorCode(1003), DriverErrorKind::Auth, null],
    'DeviceError -1005' => [fn () => TapoError::fromErrorCode(-1005), DriverErrorKind::Auth, null],
    'DeviceError -1008' => [fn () => TapoError::fromErrorCode(-1008), DriverErrorKind::Protocol, 'Device error -1008: PARAMS'],
    'HTTP timeout' => [fn () => TapoError::httpTimeout('http://192.168.1.50/'), DriverErrorKind::Timeout, null],
    'HTTP connect' => [fn () => TapoError::httpConnect('http://192.168.1.50/'), DriverErrorKind::Unreachable, 'error sending request for url (http://192.168.1.50/)'],
    'HTTP request' => [fn () => TapoError::httpRequest('http://192.168.1.50/app/handshake1'), DriverErrorKind::Unreachable, 'error sending request for url (http://192.168.1.50/app/handshake1)'],
    'HTTP body' => [fn () => TapoError::httpBody('http://192.168.1.50/app/handshake1'), DriverErrorKind::Protocol, 'request or response body error for url (http://192.168.1.50/app/handshake1)'],
    'HttpError 500' => [fn () => TapoError::httpError(500, 'Handshake1 failed'), DriverErrorKind::Protocol, 'HTTP error 500: Handshake1 failed'],
    'ResponseError' => [fn () => TapoError::responseError('TP_SESSIONID cookie not found in response'), DriverErrorKind::Protocol, 'Response error: TP_SESSIONID cookie not found in response'],
    'EmptyResult' => [fn () => TapoError::emptyResult(), DriverErrorKind::Protocol, 'Unexpected empty result'],
    'Other' => [fn () => TapoError::other('Decryption error: Error'), DriverErrorKind::Protocol, 'Decryption error: Error'],
    'Unsupported TPAP variant' => [fn () => TapoError::unsupportedTpap('pake: [0]'), DriverErrorKind::Protocol, 'Unsupported protocol: TPAP: The device uses a variant of the TPAP protocol that is not supported yet (pake: [0]). On some devices, turning on Third-Party Compatibility in the Tapo app (Me > Third-Party Services) switches the device to a protocol that is supported. If that does not help, please open an issue with this message and the device model.'],
    'Unauthorized TPAP_HASH_MISMATCH' => [fn () => TapoError::tpapHashMismatch(), DriverErrorKind::Auth, null],
    'HTTP decode' => [fn () => TapoError::httpDecode('http://192.168.1.50:80/'), DriverErrorKind::Protocol, 'error decoding response body for url (http://192.168.1.50:80/)'],
]);

test('tapo errors map to driver errors as the Rust map_error does', function (Closure $error, DriverErrorKind $kind, ?string $detail) {
    $e = TapoP110Driver::mapError($error());

    expect($e->kind)->toBe($kind)->and($e->detail)->toBe($detail);
})->with('rust error mapping');

test('a failed login and a failed request both surface the mapped error', function (Closure $error, DriverErrorKind $kind) {
    $atLogin = scriptedDriver($error(), []);
    expect(fn () => $atLogin->info())->toThrow(fn (DriverError $e) => expect($e->kind)->toBe($kind));

    $atRequest = scriptedDriver(null, [$error()]);
    expect(fn () => $atRequest->read())->toThrow(fn (DriverError $e) => expect($e->kind)->toBe($kind));
})->with('rust error mapping');

test('the session is reused, and dropped after any error so the next call logs in again', function () {
    $energy = ['current_ma' => 10, 'voltage_mv' => 230000, 'power_mw' => 2000, 'energy_wh' => 0, 'energy_mwh' => 0];
    $steps = [infoResult(), $energy, TapoError::sessionExpired('SESSION_TIMEOUT')];
    $transports = [];
    $driver = new TapoP110Driver(tapoConfig(Constants::PLUG_IP), function () use (&$transports, &$steps) {
        return $transports[] = new ScriptedTransport(null, $steps);
    });

    $driver->info();
    $r = $driver->read();
    expect(count($transports))->toBe(1)
        ->and($transports[0]->connects)->toBe(1)
        ->and($r->powerW)->toBe(2.0)->and($r->voltageV)->toBe(230.0)->and($r->currentA)->toBe(0.01);

    $steps = [$energy];
    expect(fn () => $driver->read())->toThrow(fn (DriverError $e) => expect($e->kind)->toBe(DriverErrorKind::Auth));
    $driver->read();
    expect(count($transports))->toBe(2);
});

test('a MAC that does not parse is a protocol error', function () {
    $info = infoResult();
    $info['mac'] = 'not-a-mac';
    $want = collect(klapVectors()['errors'])->firstWhere('scenario', 'bad_mac')['error'];

    expect(fn () => scriptedDriver(null, [$info])->info())
        ->toThrow(fn (DriverError $e) => expect([$e->kind->value, $e->detail])->toBe([$want['kind'], $want['detail']]));
});

test('a result missing a field is a protocol error', function () {
    $info = infoResult();
    unset($info['on_time']);

    expect(fn () => scriptedDriver(null, [$info])->info())
        ->toThrow(fn (DriverError $e) => expect($e->kind)->toBe(DriverErrorKind::Protocol)
            ->and($e->detail)->toContain('on_time'));
});

test('the password never appears in a driver error', function () {
    $plug = new FakeKlapPlug('handshake1_500');
    try {
        (new TapoP110Driver(tapoConfig($plug->address)))->info();
    } catch (DriverError $e) {
        expect($e->getMessage())->not->toContain(Constants::TAPO_PASSWORD)
            ->and((string) $e)->not->toContain(Constants::TAPO_PASSWORD);
    } finally {
        $plug->stop();
    }
});

// ----- Against a fake KLAP plug on 127.0.0.1, compared with what the Rust driver returned.

test('info and read against the fake plug match the Rust driver', function () {
    $plug = new FakeKlapPlug;
    try {
        $driver = new TapoP110Driver(tapoConfig($plug->address));
        $info = $driver->info();
        $reading = $driver->read();
    } finally {
        $plug->stop();
    }
    $want = klapVectors()['crate_check'];

    expect([$info->mac, $info->model, $info->relayOn, $info->onTimeS])
        ->toBe([$want['info']['mac'], $want['info']['model'], $want['info']['relay_on'], $want['info']['on_time_s']])
        ->and([$reading->powerW, $reading->voltageV, $reading->currentA])
        ->toBe([$want['reading']['power_w'], $want['reading']['voltage_v'], $want['reading']['current_a']])
        ->and($plug->paths)->toBe($want['paths'])
        ->and($plug->handshake2Cookie)->toBe($want['handshake2_cookie'])
        ->and($plug->requestPlains)->toBe($want['request_plains']);
});

dataset('rust error scenarios', fn () => collect(klapVectors()['errors'])
    ->reject(fn ($s) => $s['scenario'] === 'connection_refused')
    ->mapWithKeys(fn ($s) => [$s['scenario'] => [$s]])
    ->all());

test('each failure of the fake plug gives the error the Rust driver gave', function (array $s) {
    $plug = new FakeKlapPlug($s['scenario'], $s['plug_password_matches'] ? Constants::TAPO_PASSWORD : 'another-password');
    try {
        $driver = new TapoP110Driver(tapoConfig($plug->address, 500));
        $call = $s['call'];
        $driver->$call();
        $this->fail('expected a DriverError');
    } catch (DriverError $e) {
        expect(['detail' => $e->detail, 'kind' => $e->kind->value, 'message' => $e->getMessage()])->toBe($s['error'])
            ->and($plug->paths)->toBe($s['paths']);
    } finally {
        $plug->stop();
    }
})->with('rust error scenarios');

test('a refused connection is Unreachable with the reqwest text', function () {
    $s = collect(klapVectors()['errors'])->firstWhere('scenario', 'connection_refused');
    try {
        (new TapoP110Driver(tapoConfig($s['address'], 500)))->info();
        $this->fail('expected a DriverError');
    } catch (DriverError $e) {
        expect(['detail' => $e->detail, 'kind' => $e->kind->value, 'message' => $e->getMessage()])->toBe($s['error']);
    }
});

test('a plug that answers only TPAP is logged in to over TPAP', function () {
    $plug = new FakeTpapPlug;
    try {
        $info = (new TapoP110Driver(tapoConfig($plug->address)))->info();
    } finally {
        $plug->stop();
    }

    expect([$info->mac, $info->model])->toBe([Constants::PLUG_MAC, 'P110M'])
        ->and($plug->subMethods)->toBe(['discover', 'pake_register', 'pake_share']);
});

test('Tapo is registered under the Rust driver id', function () {
    $r = Registry::withDefaults();

    expect($r->isSupported('tapo.p110m'))->toBeTrue()
        ->and($r->spec('tapo.p110m')->vendor)->toBe('tplink')
        ->and($r->spec('tapo.p110m')->models)->toBe(['P110M', 'P110', 'P115'])
        ->and($r->driverForModel('tplink', 'p110m'))->toBe('tapo.p110m')
        ->and($r->driverForModel('tplink', 'P100'))->toBeNull()
        ->and($r->create('tapo.p110m', tapoConfig(Constants::PLUG_IP)))->toBeInstanceOf(TapoP110Driver::class)
        ->and($r->discoverer('tapo.p110m'))->toBeInstanceOf(TapoDiscoverer::class)
        ->and($r->vendorDiscoverer('tplink'))->toBeInstanceOf(TapoDiscoverer::class);
});

test('drivers suspend their fiber, so a silent plug does not hold up another poll', function () {
    $silent = new FakeKlapPlug('silent');
    $ok = new FakeKlapPlug;
    try {
        $slow = Amp\async(fn () => (new TapoP110Driver(tapoConfig($silent->address, 1000)))->read());
        $fast = Amp\async(function () use ($ok) {
            $start = hrtime(true);
            $r = (new TapoP110Driver(tapoConfig($ok->address, 1000)))->read();

            return [$r, (hrtime(true) - $start) / 1e6];
        });
        [$reading, $ms] = $fast->await();
        expect($reading->powerW)->toBe(234.838)->and($ms)->toBeLessThan(500)
            ->and(fn () => $slow->await())->toThrow(fn (DriverError $e) => expect($e->kind)->toBe(DriverErrorKind::Timeout));
    } finally {
        $silent->stop();
        $ok->stop();
    }
});
