<?php

declare(strict_types=1);

namespace App\Http;

use App\Actions\Sessions;
use Symfony\Component\HttpFoundation\Cookie;

/**
 * The `wl_session` cookie exactly as Rust writes it (compat.md §5):
 * `wl_session=<token>; HttpOnly; SameSite=Strict; Path=/; Max-Age=43200`, no Expires, no Secure.
 * Symfony's own rendering adds `expires=` and lowercases the attributes.
 */
final class SessionCookie extends Cookie
{
    public static function for(string $token): self
    {
        return new self(Sessions::COOKIE, $token, 0, '/', null, false, true, true, self::SAMESITE_STRICT);
    }

    public static function clear(): self
    {
        return new self(Sessions::COOKIE, '', 0, '/', null, false, true, true, self::SAMESITE_STRICT);
    }

    public function __toString(): string
    {
        return sprintf(
            '%s=%s; HttpOnly; SameSite=Strict; Path=/; Max-Age=%d',
            $this->getName(),
            (string) $this->getValue(),
            $this->getValue() === '' || $this->getValue() === null ? 0 : intdiv(Sessions::SESSION_MS, 1000),
        );
    }
}
