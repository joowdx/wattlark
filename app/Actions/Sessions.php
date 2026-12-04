<?php

declare(strict_types=1);

namespace App\Actions;

use App\Clock\Clock;
use App\Store\Store;

/**
 * Owner sessions (Rust `auth::new_session`, `session_user`; compat.md §5). The cookie carries 64
 * lowercase hex characters; the row keeps only SHA-256 of that text. Sessions last 12 h from
 * creation and are never extended or purged.
 */
final readonly class Sessions
{
    public const string COOKIE = 'wl_session';

    public const int SESSION_MS = 12 * 60 * 60 * 1000;

    public function __construct(private Store $store, private Clock $clock) {}

    /** Starts a session for `$userId` and returns its token. */
    public function create(int $userId): string
    {
        $token = bin2hex(random_bytes(32));
        $now = $this->clock->wallMs();
        $this->store->writer()->insert(
            'INSERT INTO sessions (token_hash, user_id, created_ms, expires_ms) VALUES (?, ?, ?, ?)',
            [Store::blob(self::hash($token)), $userId, $now, $now + self::SESSION_MS],
        );

        return $token;
    }

    /**
     * The owner a live token belongs to, or null.
     *
     * @return array{id: int, login: string, role: string}|null
     */
    public function owner(string $token): ?array
    {
        $r = $this->store->reader()->selectOne(
            'SELECT u.id, u.login, u.role FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = ? AND s.expires_ms > ?',
            [Store::blob(self::hash($token)), $this->clock->wallMs()],
        );
        if ($r === null || $r->role !== 'owner') {
            return null;
        }

        return ['id' => (int) $r->id, 'login' => (string) $r->login, 'role' => (string) $r->role];
    }

    public function delete(string $token): void
    {
        $this->store->writer()->delete('DELETE FROM sessions WHERE token_hash = ?', [Store::blob(self::hash($token))]);
    }

    private static function hash(string $token): string
    {
        return hash('sha256', $token, true);
    }
}
