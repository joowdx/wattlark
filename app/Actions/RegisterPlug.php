<?php

declare(strict_types=1);

namespace App\Actions;

use App\Clock\Clock;
use App\Domain\Mac;
use App\Domain\MacError;
use App\Drivers\Registry;
use App\Store\Accounts;
use App\Store\Audit;
use App\Store\AuditWrite;
use App\Store\Device;
use App\Store\Devices;
use App\Store\Machines;
use App\Store\NewDevice;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Database\QueryException;
use LogicException;
use stdClass;

/**
 * Rust `api::devices::create`: registers a plug, optionally straight onto a machine. Model and
 * IP default from the shop's last scan. The recorder starts polling it once it sees the row.
 */
final readonly class RegisterPlug
{
    public function __construct(private Store $store, private Clock $clock, private Registry $registry) {}

    public function handle(int $actor, int $shopId, string $mac, string $driver, int $accountId, ?string $ip, ?int $machineId): Device
    {
        try {
            $mac = Mac::parse($mac);
        } catch (MacError) {
            throw Refusal::invalid('mac', 'not a MAC address');
        }
        if ($ip !== null && filter_var($ip, FILTER_VALIDATE_IP) === false) {
            throw Refusal::invalid('ip', 'not an IP address');
        }
        $spec = $this->registry->spec($driver)
            ?? throw Refusal::unprocessable('unsupported_driver', 'no driver named '.self::debugString($driver));
        ShopRules::require($this->store, $shopId);
        $found = Scan::found($shopId, $mac);
        $model = $found['model'] ?? null;
        $ip ??= $found['ip'] ?? null;
        $now = $this->clock->wallMs();

        return $this->store->transaction(function (ConnectionInterface $db) use ($actor, $shopId, $mac, $driver, $accountId, $ip, $machineId, $model, $now, $spec): Device {
            $account = Accounts::get($db, $accountId);
            if ($account === null || $account->shopId !== $shopId) {
                throw Refusal::invalid('account_id', 'no such account in this shop');
            }
            if ($account->vendor !== $spec->vendor) {
                throw Refusal::invalid('account_id', 'the account is for another vendor');
            }
            $machine = null;
            if ($machineId !== null) {
                $machine = Machines::get($db, $machineId);
                if ($machine === null || $machine->shopId !== $shopId) {
                    throw Refusal::invalid('machine_id', 'no such machine in this shop');
                }
            }
            if (Devices::byMac($db, $mac) !== null) {
                throw self::macTaken();
            }
            try {
                $id = Devices::create($db, new NewDevice($shopId, $mac, $driver, $account->id, $model, $ip), $now);
            } catch (QueryException $e) {
                throw Store::isUniqueViolation($e, 'devices.mac') ? self::macTaken() : $e;
            }
            $data = new stdClass;
            $data->mac = (string) $mac;
            $data->driver = $driver;
            $data->account_id = $account->id;
            $data->ip = $ip;
            $data->model = $model;
            if ($machine !== null) {
                $old = Machines::openForMachine($db, $machine->id);
                if ($old !== null) {
                    Machines::close($db, $old[0], $now);
                    $data->replaced_device_id = $old[1];
                }
                Machines::open($db, $shopId, $machine->id, $id, $now);
                $data->machine_id = $machine->id;
            }
            Audit::append($db, $now, new AuditWrite($actor, $shopId, 'device', $id, 'create', $data));

            return Devices::get($db, $id) ?? throw new LogicException('just inserted');
        });
    }

    private static function macTaken(): Refusal
    {
        return Refusal::conflict('mac_taken', 'a device with this MAC is already registered');
    }

    /** Rust `{:?}` of a str: quoted, with `"` and `\` and control characters escaped. */
    private static function debugString(string $s): string
    {
        $escaped = preg_replace_callback('/[\x00-\x1f\x7f"\\\\]/', static fn (array $m): string => match ($m[0]) {
            '"' => '\\"', '\\' => '\\\\', "\n" => '\\n', "\r" => '\\r', "\t" => '\\t', "\0" => '\\0',
            default => sprintf('\\u{%x}', ord($m[0])),
        }, $s);

        return '"'.$escaped.'"';
    }
}
