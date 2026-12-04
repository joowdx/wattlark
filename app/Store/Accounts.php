<?php

declare(strict_types=1);

namespace App\Store;

use App\Secrets\DecryptError;
use App\Secrets\Sealer;
use App\Secrets\Secret;
use Illuminate\Database\ConnectionInterface;
use LogicException;
use SensitiveParameter;

/**
 * Vendor accounts (`store/accounts.rs`, data-model.md vendor_accounts). The ciphertext is never
 * selected into an `Account`; only `credentials` reads it, to hand a decrypted Secret to a driver.
 */
final class Accounts
{
    public const array VENDORS = ['tplink'];

    public const string STATUS_OK = 'ok';

    public const string STATUS_NEEDS_PASSWORD = 'needs_password';

    private const string COLS = 'id, shop_id, vendor, login, status, password_set_ms';

    /** @return list<Account> */
    public static function list(ConnectionInterface $db, int $shopId): array
    {
        return array_map(Account::fromRow(...), $db->select('SELECT '.self::COLS.' FROM vendor_accounts WHERE shop_id = ? ORDER BY id', [$shopId]));
    }

    public static function get(ConnectionInterface $db, int $id): ?Account
    {
        $r = $db->selectOne('SELECT '.self::COLS.' FROM vendor_accounts WHERE id = ?', [$id], false);

        return $r === null ? null : Account::fromRow($r);
    }

    /**
     * Creates the account. The password is sealed with the account id as AAD, so the row is
     * inserted first with `x''` and `zeroblob(24)` and its ciphertext written in the same
     * transaction (compat.md section 3).
     */
    public static function create(
        ConnectionInterface $db,
        Sealer $key,
        int $shopId,
        string $vendor,
        string $login,
        #[SensitiveParameter] Secret $password,
        int $nowMs,
    ): Account {
        $run = static function (ConnectionInterface $tx) use ($key, $shopId, $vendor, $login, $password, $nowMs): Account {
            $id = Store::insertId(
                $tx,
                "INSERT INTO vendor_accounts (shop_id, vendor, login, password_ct, password_nonce, password_set_ms)
                 VALUES (?, ?, ?, x'', zeroblob(24), ?)",
                [$shopId, $vendor, $login, $nowMs],
            );
            self::setPassword($tx, $key, $id, $password, $nowMs);

            return self::get($tx, $id) ?? throw new LogicException('just inserted');
        };

        // Never leave a row with an empty ciphertext behind.
        return $db->transactionLevel() > 0 ? $run($db) : $db->transaction($run);
    }

    /** Replaces the stored password. The status stays as it is until the next poll succeeds. */
    public static function setPassword(
        ConnectionInterface $db,
        Sealer $key,
        int $id,
        #[SensitiveParameter] Secret $password,
        int $nowMs,
    ): ?Account {
        $sealed = $key->encrypt($id, $password);
        $db->update(
            'UPDATE vendor_accounts SET password_ct = ?, password_nonce = ?, password_set_ms = ? WHERE id = ?',
            [Store::blob($sealed->ciphertext), Store::blob($sealed->nonce), $nowMs, $id],
        );

        return self::get($db, $id);
    }

    /**
     * Login and decrypted password for a driver, or null for an unknown account. A password that
     * does not decrypt comes back as the DecryptError, as Rust's `Result<Secret, DecryptError>`.
     *
     * @return array{string, Secret|DecryptError}|null
     */
    public static function credentials(ConnectionInterface $db, Sealer $key, int $id): ?array
    {
        $r = $db->selectOne('SELECT login, password_ct, password_nonce FROM vendor_accounts WHERE id = ?', [$id]);
        if ($r === null) {
            return null;
        }
        try {
            $secret = $key->decrypt($id, (string) $r->password_ct, (string) $r->password_nonce);
        } catch (DecryptError $e) {
            $secret = $e;
        }

        return [(string) $r->login, $secret];
    }

    /**
     * Moves the account to `$status` if it is not there already, with an `account/status_change`
     * audit entry (actor null) in the same transaction. Returns true if it changed. Several
     * pollers may race to report the same change; only the first one writes.
     */
    public static function changeStatus(ConnectionInterface $db, int $nowMs, int $id, string $status, string $reason): bool
    {
        $run = static function (ConnectionInterface $tx) use ($nowMs, $id, $status, $reason): bool {
            $shop = $tx->selectOne(
                'UPDATE vendor_accounts SET status = ? WHERE id = ? AND status <> ? RETURNING shop_id',
                [$status, $id, $status],
                false,
            );
            if ($shop === null) {
                return false;
            }
            Audit::append($tx, $nowMs, new AuditWrite(
                actor: null,
                shop: (int) $shop->shop_id,
                entity: 'account',
                entityId: $id,
                action: 'status_change',
                data: (object) ['status' => $status, 'reason' => $reason],
            ));

            return true;
        };

        return $db->transactionLevel() > 0 ? $run($db) : $db->transaction($run);
    }
}
