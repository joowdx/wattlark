<?php

declare(strict_types=1);

namespace App\Actions;

use App\Domain\Mac;
use App\Drivers\Credentials;
use App\Drivers\DriverError;
use App\Drivers\DriverErrorKind;
use App\Drivers\Registry;
use App\Secrets\DecryptError;
use App\Secrets\Sealer;
use App\Store\Accounts;
use App\Store\Devices;
use App\Store\Store;
use Illuminate\Support\Facades\Cache;

/**
 * Rust `api::scan::scan`: asks the LAN for the account's plugs. One scan per shop at a time (a
 * cache lock, so it holds across PHP workers); the last result per shop is kept in the cache
 * under `scan:<shop>` so a registration can take the model and IP from it.
 */
final readonly class Scan
{
    public const string BROADCAST = '255.255.255.255';

    public function __construct(private Store $store, private Sealer $sealer, private Registry $registry) {}

    /**
     * @return list<array{mac: string, ip: string, model: string, driver: ?string, registered_device_id: ?int}>
     */
    public function handle(int $shopId, int $accountId, ?int $timeoutS, ?string $target): array
    {
        $timeoutS ??= 5;
        if ($timeoutS < 1 || $timeoutS > 60) {
            throw Refusal::invalid('timeout_s', 'must be 1–60 seconds');
        }
        if ($target === null) {
            $target = self::BROADCAST;
        } else {
            $target = trim($target, " \t\n\r\x0B\x0C");
            if (filter_var($target, FILTER_VALIDATE_IP, FILTER_FLAG_IPV4) === false) {
                throw Refusal::invalid('target', 'must be an IPv4 address');
            }
        }
        ShopRules::require($this->store, $shopId);
        $db = $this->store->reader();
        $account = Accounts::get($db, $accountId);
        if ($account === null || $account->shopId !== $shopId) {
            throw Refusal::invalid('account_id', 'no such account in this shop');
        }
        [$login, $password] = Accounts::credentials($db, $this->sealer, $account->id) ?? throw Refusal::notFound();
        if ($password instanceof DecryptError) {
            throw Refusal::invalid('account_id', 'the stored password cannot be decrypted; set it again');
        }
        $discoverer = $this->registry->vendorDiscoverer($account->vendor)
            ?? throw Refusal::unprocessable('unsupported_driver', 'no discovery for this vendor');
        $lock = Cache::lock('scan_running:'.$shopId, 120);
        if (! $lock->get()) {
            throw Refusal::conflict('scan_running', 'a scan of this shop is already running');
        }
        try {
            try {
                $plugs = $discoverer->discover($target, new Credentials($login, $password->expose()), $timeoutS * 1000);
            } catch (DriverError $e) {
                throw $e->kind === DriverErrorKind::Auth
                    ? Refusal::unprocessable('password_refused', "the plugs refused this account's password")
                    : Refusal::upstream('scan_failed', $e->getMessage());
            }
            $found = [];
            $out = [];
            foreach ($plugs as $p) {
                $mac = (string) Mac::parse($p->mac);
                $found[] = ['mac' => $mac, 'ip' => $p->ip, 'model' => $p->model];
                $out[] = [
                    'mac' => $mac,
                    'ip' => $p->ip,
                    'model' => $p->model,
                    'driver' => $this->registry->driverForModel($account->vendor, $p->model),
                    'registered_device_id' => Devices::byMac($db, Mac::parse($mac))?->id,
                ];
            }
            Cache::forever(self::cacheKey($shopId), $found);

            return $out;
        } finally {
            $lock->release();
        }
    }

    /**
     * What the shop's last scan saw at `$mac`.
     *
     * @return array{mac: string, ip: string, model: string}|null
     */
    public static function found(int $shopId, Mac $mac): ?array
    {
        foreach ((array) Cache::get(self::cacheKey($shopId), []) as $f) {
            if ($f['mac'] === (string) $mac) {
                return $f;
            }
        }

        return null;
    }

    private static function cacheKey(int $shopId): string
    {
        return 'scan:'.$shopId;
    }
}
