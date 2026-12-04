<?php

declare(strict_types=1);

namespace App\Support;

/** The return path after signing in (Rust `safe_next` and `encode`, 005 research R7). */
final class SafePath
{
    /** A local path on this server, or `/`. */
    public static function next(?string $next): string
    {
        $ok = $next !== null
            && str_starts_with($next, '/')
            && ! str_starts_with($next, '//')
            && ! str_starts_with($next, '/\\')
            && preg_match('//u', $next) === 1
            && preg_match('/[\x{00}-\x{1f}\x{7f}-\x{9f}]/u', $next) === 0;

        return $ok ? $next : '/';
    }

    /** Percent-encodes everything but unreserved characters and `/`. */
    public static function encode(string $s): string
    {
        return (string) preg_replace_callback(
            '/[^A-Za-z0-9\-._~\/]/',
            static fn (array $m): string => sprintf('%%%02X', ord($m[0])),
            $s,
        );
    }
}
