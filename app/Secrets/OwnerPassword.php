<?php

declare(strict_types=1);

namespace App\Secrets;

/**
 * Owner login passwords (compat.md section 4): Argon2id v19, m=19456, t=2, p=1 (the Rust
 * `Argon2::default()`), stored as a PHC string. Verification reads the parameters from the string.
 */
final class OwnerPassword
{
    public const array OPTIONS = ['memory_cost' => 19456, 'time_cost' => 2, 'threads' => 1];

    /** A hash of a random throwaway password with the same parameters, for unknown logins. */
    private const string DUMMY = '$argon2id$v=19$m=19456,t=2,p=1$ZXdCUjBlY2FXV0lYT3Eubg$oDdqtBHhMgQOk/3N4OGdWpkSYHuj9rj0V9n62oxOpAg';

    public static function hash(Secret $password): string
    {
        return password_hash($password->expose(), PASSWORD_ARGON2ID, self::OPTIONS);
    }

    /** Only Argon2 PHC strings are accepted, as in Rust; anything else is false. */
    public static function verify(string $phc, Secret $password): bool
    {
        return str_starts_with($phc, '$argon2') && password_verify($password->expose(), $phc);
    }

    /** For an unknown login: costs one hash like a real check, always false. */
    public static function dummyVerify(Secret $password): bool
    {
        password_verify($password->expose(), self::DUMMY);

        return false;
    }
}
