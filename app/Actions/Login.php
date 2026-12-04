<?php

declare(strict_types=1);

namespace App\Actions;

use App\Secrets\OwnerPassword;
use App\Secrets\Secret;
use App\Store\Store;
use Illuminate\Support\Facades\RateLimiter;
use SensitiveParameter;

/**
 * Signs the owner in (Rust `api::auth::login`). Five failures from one address within a minute
 * block further attempts, checked before the password (compat.md §5). An unknown login still
 * costs one hash.
 */
final readonly class Login
{
    public const int FAILURES_PER_MINUTE = 5;

    public function __construct(private Store $store, private Sessions $sessions) {}

    /** @return array{user: array{id: int, login: string, role: string}, token: string} */
    public function handle(string $ip, string $login, #[SensitiveParameter] Secret $password): array
    {
        $key = 'login:'.$ip;
        if (RateLimiter::tooManyAttempts($key, self::FAILURES_PER_MINUTE)) {
            throw Refusal::rateLimited();
        }
        $r = $this->store->reader()->selectOne('SELECT id, login, role, password_hash FROM users WHERE login = ?', [$login]);
        $ok = $r === null
            ? OwnerPassword::dummyVerify($password)
            : OwnerPassword::verify((string) $r->password_hash, $password);
        if ($r === null || ! $ok) {
            RateLimiter::hit($key, 60);
            throw Refusal::badCredentials();
        }
        $user = ['id' => (int) $r->id, 'login' => (string) $r->login, 'role' => (string) $r->role];

        return ['user' => $user, 'token' => $this->sessions->create($user['id'])];
    }
}
