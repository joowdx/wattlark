<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use Amp\Cancellation;
use Amp\CancelledException;
use Amp\TimeoutCancellation;
use App\Domain\Mac;
use App\Domain\MacError;
use App\Drivers\DeviceInfo;
use App\Drivers\DriverConfig;
use App\Drivers\DriverError;
use App\Drivers\DriverSpec;
use App\Drivers\PlugDriver;
use App\Drivers\Reading;
use App\Drivers\Registry;
use Closure;

/**
 * Tapo P110M (and P110, P115) over TPAP, or KLAP when the plug does not take TPAP: port of
 * wattlark-drivers tapo.rs `TapoDriver`.
 *
 * The session is kept between calls and dropped after any error, so the next call logs in again
 * (Rust drops its handler the same way). Login and each call get their own timeout of
 * config.timeoutMs. Calls suspend the current fiber on I/O and also work outside one.
 */
final class TapoP110Driver implements PlugDriver
{
    public const string DRIVER = 'tapo.p110m';

    public const string VENDOR = 'tplink';

    public const array MODELS = ['P110M', 'P110', 'P115'];

    /** Device error codes that mean the credentials were refused (research.md R1). */
    public const array AUTH_CODES = [-1501, 1111, 1100, 1003, -1005];

    private ?TapoTransport $transport = null;

    /** @var Closure(DriverConfig): TapoTransport */
    private readonly Closure $transports;

    /** @param  (Closure(DriverConfig): TapoTransport)|null  $transports  for tests */
    public function __construct(private readonly DriverConfig $config, ?Closure $transports = null)
    {
        $this->transports = $transports ?? static fn (DriverConfig $c): TapoTransport => new TapoProtocol(
            $c->ip,
            $c->credentials,
            $c->timeoutMs / 1000,
        );
    }

    public static function register(Registry $registry): void
    {
        $registry->register(new DriverSpec(
            self::DRIVER,
            self::VENDOR,
            self::MODELS,
            static fn (DriverConfig $config): PlugDriver => new self($config),
        ));
        $registry->registerDiscoverer(self::VENDOR, new TapoDiscoverer);
    }

    /** tapo.rs map_error. */
    public static function mapError(TapoError $e): DriverError
    {
        return match (true) {
            $e->kind === TapoErrorKind::Unauthorized => DriverError::auth(),
            $e->kind === TapoErrorKind::DeviceError && in_array($e->errorCode, self::AUTH_CODES, true) => DriverError::auth(),
            $e->kind === TapoErrorKind::HttpTimeout => DriverError::timeout(),
            $e->kind === TapoErrorKind::HttpConnect, $e->kind === TapoErrorKind::HttpRequest => DriverError::unreachable($e->getMessage()),
            default => DriverError::protocol($e->getMessage()),
        };
    }

    public function info(): DeviceInfo
    {
        $i = $this->call(TapoTransport::GET_DEVICE_INFO, static fn (array $r): array => [
            'mac' => self::field($r, 'mac', 'string'),
            'model' => self::field($r, 'model', 'string'),
            'device_on' => self::field($r, 'device_on', 'bool'),
            'on_time' => self::field($r, 'on_time', 'int'),
        ]);
        try {
            $mac = (string) Mac::parse($i['mac']);
        } catch (MacError $e) {
            throw DriverError::protocol('bad MAC from device: '.$e->getMessage());
        }

        return new DeviceInfo($mac, $i['model'], $i['device_on'], $i['on_time']);
    }

    public function read(): Reading
    {
        return $this->call(TapoTransport::GET_ENERGY_METER_DATA, static fn (array $m): Reading => new Reading(
            powerW: self::field($m, 'power_mw', 'int') / 1000.0,
            voltageV: self::field($m, 'voltage_mv', 'int') / 1000.0,
            currentA: self::field($m, 'current_ma', 'int') / 1000.0,
        ));
    }

    /**
     * Runs one request and reads its result; drops the session after any error, as Rust does.
     *
     * @template T
     *
     * @param  Closure(array<string, mixed>): T  $parse
     * @return T
     */
    private function call(string $method, Closure $parse): mixed
    {
        try {
            if ($this->transport === null) {
                $transport = ($this->transports)($this->config);
                $transport->connect($this->deadline());
                $this->transport = $transport;
            }

            return $parse($this->transport->request($method, $this->deadline()));
        } catch (TapoError $e) {
            $this->transport = null;

            throw self::mapError($e);
        } catch (CancelledException) {
            $this->transport = null;

            throw DriverError::timeout();
        }
    }

    private function deadline(): Cancellation
    {
        return new TimeoutCancellation($this->config->timeoutMs / 1000, 'Tapo call timed out');
    }

    /** A field of a result, typed as serde requires it; otherwise the crate's Serde error. */
    private static function field(array $result, string $name, string $type): mixed
    {
        $v = $result[$name] ?? null;
        $ok = match ($type) {
            'string' => is_string($v),
            'bool' => is_bool($v),
            'int' => is_int($v) && $v >= 0,
        };
        if (! $ok) {
            throw TapoError::serde($v === null ? "missing field `$name`" : "invalid type for field `$name`, expected $type");
        }

        return $v;
    }
}
