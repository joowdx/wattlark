<?php

declare(strict_types=1);

namespace App\Actions;

use App\Clock\Clock;
use App\Secrets\Sealer;
use App\Secrets\Secret;
use App\Store\Account;
use App\Store\Accounts;
use App\Store\Audit;
use App\Store\AuditWrite;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Database\QueryException;
use SensitiveParameter;

/** Rust `api::accounts::create`. The password is sealed at rest and never returned. */
final readonly class AddAccount
{
    public function __construct(private Store $store, private Clock $clock, private Sealer $sealer) {}

    public function handle(int $actor, int $shopId, string $vendor, string $login, #[SensitiveParameter] Secret $password): Account
    {
        if (! in_array($vendor, Accounts::VENDORS, true)) {
            throw Refusal::invalid('vendor', 'vendor must be tplink');
        }
        $login = Store::trim($login);
        if ($login === '' || mb_strlen($login, 'UTF-8') > 254) {
            throw Refusal::invalid('login', 'login must be 1–254 characters');
        }
        self::checkPassword($password);
        ShopRules::require($this->store, $shopId);
        $now = $this->clock->wallMs();

        return $this->store->transaction(function (ConnectionInterface $db) use ($actor, $shopId, $vendor, $login, $password, $now): Account {
            try {
                $a = Accounts::create($db, $this->sealer, $shopId, $vendor, $login, $password, $now);
            } catch (QueryException $e) {
                // The message names the column only; the bindings never leave this frame.
                throw Store::isUniqueViolation($e, 'vendor_accounts.login')
                    ? Refusal::conflict('login_taken', 'this login is already added to this shop')
                    : $e;
            }
            Audit::append($db, $now, new AuditWrite($actor, $shopId, 'account', $a->id, 'create',
                ['vendor' => $a->vendor, 'login' => $a->login, 'password' => '<set>']));

            return $a;
        });
    }

    public static function checkPassword(#[SensitiveParameter] Secret $password): void
    {
        if ($password->expose() === '') {
            throw Refusal::invalid('password', 'password must not be empty');
        }
    }
}
