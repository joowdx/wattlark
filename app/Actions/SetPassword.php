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
use SensitiveParameter;

/**
 * Rust `api::accounts::set_password`. The recorder notices the new `password_set_ms` and
 * reconnects the account's plugs (Rust calls `supervisor.reload_account`).
 */
final readonly class SetPassword
{
    public function __construct(private Store $store, private Clock $clock, private Sealer $sealer) {}

    public function handle(int $actor, int $id, #[SensitiveParameter] Secret $password): Account
    {
        AddAccount::checkPassword($password);
        $now = $this->clock->wallMs();

        return $this->store->transaction(function (ConnectionInterface $db) use ($actor, $id, $password, $now): Account {
            $before = Accounts::get($db, $id) ?? throw Refusal::notFound();
            $a = Accounts::setPassword($db, $this->sealer, $id, $password, $now) ?? throw Refusal::notFound();
            Audit::append($db, $now, new AuditWrite($actor, $before->shopId, 'account', $id, 'set_password',
                ['password' => '<set>']));

            return $a;
        });
    }
}
