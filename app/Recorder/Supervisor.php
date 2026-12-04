<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Domain\Mac;
use App\Drivers\Credentials;
use App\Secrets\DecryptError;
use App\Secrets\Sealer;
use App\Store\Accounts;
use Illuminate\Support\Facades\Log;
use Throwable;

/**
 * Keeps one poller per enabled device (port of `supervisor.rs`). The web process only writes the
 * database, so instead of Rust's `reload`/`stop`/`announce` calls from the API, `reconcile()`
 * reads every device each tick and:
 *
 *  - starts a poller for an enabled device that has none (Rust `reload` → spawn);
 *  - hands a running poller its new configuration when shop, MAC, driver, account, model,
 *    address, gap threshold, machine or the account's login/password changed (Rust `reload` →
 *    `send_replace`; the poller keeps its open gap and relay state);
 *  - stops the poller of a disabled or vanished device and shows it as `disabled` since its
 *    last `device_disabled` event (Rust `stop` + `announce`);
 *  - rewrites every shop's live snapshot.
 */
final class Supervisor
{
    /** @var array<int, Poller> */
    private array $running = [];

    /** @var array<int, string> configuration fingerprint each poller was last given */
    private array $fingerprints = [];

    public function __construct(private readonly PollerDeps $deps, private readonly Sealer $sealer) {}

    public function live(): LiveState
    {
        return $this->deps->live;
    }

    /** @return list<int> ids of devices with a running poller */
    public function running(): array
    {
        return array_keys($this->running);
    }

    public function poller(int $device): ?Poller
    {
        return $this->running[$device] ?? null;
    }

    public function reconcile(): void
    {
        $db = $this->deps->store->reader();
        $rows = $db->select(
            "SELECT d.id, d.shop_id, d.mac, d.driver, d.account_id, d.model, d.last_ip, d.enabled,
                    s.gap_threshold_s, md.machine_id, a.login, hex(a.password_nonce) AS nonce,
                    CASE WHEN d.enabled = 0 THEN
                        (SELECT max(e.started_ms) FROM events e
                         WHERE e.device_id = d.id AND e.kind = 'device_disabled')
                    END AS disabled_ms
             FROM devices d JOIN shops s ON s.id = d.shop_id
             LEFT JOIN machine_devices md ON md.device_id = d.id AND md.to_ms IS NULL
             LEFT JOIN vendor_accounts a ON a.id = d.account_id
             ORDER BY d.id",
            [],
            false,
        );
        $seen = [];
        $stopped = false;
        foreach ($rows as $r) {
            $id = (int) $r->id;
            $seen[$id] = true;
            if ((bool) $r->enabled) {
                $this->ensureRunning($id, $r);

                continue;
            }
            $stopped = $this->stop($id) || $stopped;
            $this->announceDisabled($id, $r);
        }
        foreach (array_keys($this->running) as $id) {
            if (! isset($seen[$id])) {
                $stopped = $this->stop($id) || $stopped;
            }
        }
        if ($stopped) {
            $this->deps->writer->flush();
        }
        $shops = array_map(
            static fn (object $s): int => (int) $s->id,
            $db->select('SELECT id FROM shops ORDER BY id', [], false),
        );
        $this->deps->live->publish($this->deps->clock->wallMs(), $shops);
    }

    /** Stops every poller (shutdown). */
    public function stopAll(): void
    {
        foreach ($this->running as $p) {
            $p->stop();
        }
        $this->running = [];
        $this->fingerprints = [];
    }

    private function ensureRunning(int $id, object $r): void
    {
        $fp = self::fingerprint($r);
        $p = $this->running[$id] ?? null;
        if ($p !== null && ! $p->finished()) {
            if (($this->fingerprints[$id] ?? null) !== $fp) {
                $conf = $this->load($id, $r);
                $this->fingerprints[$id] = $fp;
                if ($conf !== null) {
                    $p->update($conf);
                }
            }

            return;
        }
        $conf = $this->load($id, $r);
        if ($conf === null) {
            return;
        }
        $this->fingerprints[$id] = $fp;
        $this->running[$id] = Poller::start($this->deps, $conf);
    }

    private function stop(int $id): bool
    {
        $p = $this->running[$id] ?? null;
        unset($this->running[$id], $this->fingerprints[$id]);
        if ($p === null) {
            return false;
        }
        $p->stop();
        $this->deps->live->remove($id);

        return true;
    }

    private function announceDisabled(int $id, object $r): void
    {
        $prev = $this->deps->live->get($id);
        $since = $r->disabled_ms !== null
            ? (int) $r->disabled_ms
            : ($prev !== null && $prev['state'] === 'disabled' ? $prev['since_ms'] : $this->deps->clock->wallMs());
        $this->deps->live->announce($id, [
            'shop' => (int) $r->shop_id,
            'machine' => $r->machine_id === null ? null : (int) $r->machine_id,
            'state' => 'disabled',
            'gap_cause' => null,
            'since_ms' => $since,
            'ip' => $r->last_ip === null ? null : (string) $r->last_ip,
            'last_reading' => null,
            'reading_no' => $prev['reading_no'] ?? 0,
            'tick_mono' => PHP_INT_MIN,
        ]);
    }

    private static function fingerprint(object $r): string
    {
        return implode('|', [
            $r->shop_id, $r->mac, $r->driver, $r->account_id, $r->model === null ? '0' : '1',
            $r->last_ip ?? '-', $r->gap_threshold_s, $r->machine_id ?? '-', $r->login ?? '-', $r->nonce ?? '-',
        ]);
    }

    /** The poller configuration (Rust `Supervisor::load`); the password is decrypted here only. */
    private function load(int $id, object $r): ?DeviceConf
    {
        try {
            $mac = Mac::parse((string) $r->mac);
        } catch (Throwable $e) {
            Log::error('device has an invalid MAC', ['device' => $id]);

            return null;
        }
        $account = (int) $r->account_id;
        $credentials = null;
        $creds = Accounts::credentials($this->deps->store->reader(), $this->sealer, $account);
        if ($creds !== null) {
            [$login, $secret] = $creds;
            if ($secret instanceof DecryptError) {
                Log::warning('stored password cannot be decrypted with this master key', ['account' => $account]);
                try {
                    Accounts::changeStatus(
                        $this->deps->store->writer(),
                        $this->deps->clock->wallMs(),
                        $account,
                        Accounts::STATUS_NEEDS_PASSWORD,
                        'stored password cannot be decrypted with this master key',
                    );
                } catch (Throwable $e) {
                    Log::warning('cannot store account status', ['account' => $account, 'error' => $e->getMessage()]);
                }
            } else {
                $credentials = new Credentials($login, $secret->expose());
            }
        }

        return new DeviceConf(
            device: $id,
            shop: (int) $r->shop_id,
            machine: $r->machine_id === null ? null : (int) $r->machine_id,
            mac: $mac,
            driver: (string) $r->driver,
            account: $account,
            modelKnown: $r->model !== null,
            ip: $r->last_ip === null ? null : (string) $r->last_ip,
            credentials: $credentials,
            gapThresholdMs: (int) $r->gap_threshold_s * 1000,
        );
    }
}
