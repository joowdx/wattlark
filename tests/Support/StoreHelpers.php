<?php

declare(strict_types=1);

namespace Tests\Support;

use App\Secrets\OwnerPassword;
use App\Secrets\Secret;
use App\Store\Audit;
use App\Store\AuditWrite;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;

/**
 * Store-level stand-ins for `TestApp::with_owner` while the HTTP API is not built: open the
 * migrated store and write what `POST /api/setup` writes (the owner row and audit seq 1).
 */
trait StoreHelpers
{
    public function openStore(): Store
    {
        return Store::open();
    }

    public function nowMs(): int
    {
        return (int) floor(microtime(true) * 1000);
    }

    /** Setup as `api::auth::setup` does it, in one transaction. Returns the owner's user id. */
    public function setupOwnerInStore(Store $store, int $nowMs, string $login = Constants::OWNER_LOGIN): int
    {
        $hash = OwnerPassword::hash(new Secret(Constants::OWNER_PASSWORD));

        return $store->transaction(function (ConnectionInterface $db) use ($hash, $nowMs, $login): int {
            $id = Store::insertId(
                $db,
                "INSERT INTO users (login, password_hash, role, created_ms) VALUES (?, ?, 'owner', ?)",
                [$login, $hash, $nowMs],
            );
            Audit::append($db, $nowMs, new AuditWrite(
                actor: null,
                shop: null,
                entity: 'user',
                entityId: $id,
                action: 'create',
                data: (object) ['login' => $login, 'role' => 'owner', 'password' => '<set>'],
            ));

            return $id;
        });
    }
}
