<?php

declare(strict_types=1);

namespace App\Actions;

use App\Clock\Clock;
use App\Secrets\OwnerPassword;
use App\Secrets\Secret;
use App\Store\Audit;
use App\Store\AuditWrite;
use App\Store\Store;
use Illuminate\Database\ConnectionInterface;
use SensitiveParameter;

/**
 * Creates the one owner and signs them in (Rust `api::auth::setup`). The loopback and audit
 * checks run first, in the middleware (compat.md §5 order: not_local → audit_broken → 400 → 409).
 */
final readonly class Setup
{
    public const int MIN_PASSWORD = 10;

    public function __construct(private Store $store, private Clock $clock, private Sessions $sessions) {}

    /** @return array{user: array{id: int, login: string, role: string}, token: string} */
    public function handle(string $login, #[SensitiveParameter] Secret $password): array
    {
        self::checkLogin($login);
        if (mb_strlen($password->expose(), 'UTF-8') < self::MIN_PASSWORD) {
            throw Refusal::invalid('password', 'password must be at least 10 characters');
        }
        $hash = OwnerPassword::hash($password);
        $now = $this->clock->wallMs();
        $id = $this->store->transaction(function (ConnectionInterface $db) use ($login, $hash, $now): int {
            if ((int) $db->scalar('SELECT count(*) FROM users') > 0) {
                throw Refusal::conflict('already_set_up', 'an owner already exists');
            }
            $id = Store::insertId(
                $db,
                "INSERT INTO users (login, password_hash, role, created_ms) VALUES (?, ?, 'owner', ?)",
                [$login, $hash, $now],
            );
            Audit::append($db, $now, new AuditWrite(null, null, 'user', $id, 'create',
                ['login' => $login, 'role' => 'owner', 'password' => '<set>']));

            return $id;
        });

        return [
            'user' => ['id' => $id, 'login' => $login, 'role' => 'owner'],
            'token' => $this->sessions->create($id),
        ];
    }

    /** 3–64 characters with no surrounding whitespace. */
    public static function checkLogin(string $login): void
    {
        $n = mb_strlen($login, 'UTF-8');
        if ($n < 3 || $n > 64 || Store::trim($login) !== $login) {
            throw Refusal::invalid('login', 'login must be 3–64 characters, no outer spaces');
        }
    }
}
