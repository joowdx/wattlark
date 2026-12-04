<?php

declare(strict_types=1);

namespace App\Console\Commands\Serve;

use Stringable;

/**
 * An IP address and port, as Rust's `SocketAddr` parses `WATTLARK_BIND`: `a.b.c.d:port` or
 * `[v6]:port`, no host names.
 */
final readonly class BindAddress implements Stringable
{
    private function __construct(public string $ip, public int $port) {}

    /** @throws StartError */
    public static function parse(string $value): self
    {
        if (preg_match('/^\[([0-9A-Fa-f:.]+)\]:(\d{1,5})$/', $value, $m) === 1) {
            $ok = filter_var($m[1], FILTER_VALIDATE_IP, FILTER_FLAG_IPV6) !== false;
        } elseif (preg_match('/^([0-9.]+):(\d{1,5})$/', $value, $m) === 1) {
            $ok = filter_var($m[1], FILTER_VALIDATE_IP, FILTER_FLAG_IPV4) !== false;
        } else {
            $ok = false;
        }
        if (! $ok || (int) $m[2] > 65535) {
            throw StartError::bind($value);
        }

        return new self(strtolower(inet_ntop((string) inet_pton($m[1])) ?: $m[1]), (int) $m[2]);
    }

    public static function loopback(int $port): self
    {
        return new self('127.0.0.1', $port);
    }

    public function isV6(): bool
    {
        return str_contains($this->ip, ':');
    }

    /** `0.0.0.0` or `::`: every interface. */
    public function isWildcard(): bool
    {
        return $this->ip === '0.0.0.0' || $this->ip === '::';
    }

    /** The host part as written in an address: `[v6]` bracketed. */
    public function host(): string
    {
        return $this->isV6() ? "[{$this->ip}]" : $this->ip;
    }

    /** Where a local client reaches this listener. */
    public function connectHost(): string
    {
        if ($this->isWildcard()) {
            return $this->isV6() ? '[::1]' : '127.0.0.1';
        }

        return $this->host();
    }

    public function equals(self $other): bool
    {
        return $this->ip === $other->ip && $this->port === $other->port;
    }

    public function __toString(): string
    {
        return $this->host().':'.$this->port;
    }

    /**
     * What the web server listens on (Rust `serve`, research.md R11): `127.0.0.1:<port>` until an
     * owner exists; then a wildcard bind replaces it, and any other bind is added beside it.
     *
     * @return list<self>
     */
    public static function listeners(self $bind, bool $hasOwner): array
    {
        $loopback = self::loopback($bind->port);
        if (! $hasOwner || $bind->equals($loopback)) {
            return [$loopback];
        }
        if ($bind->isWildcard()) {
            return [$bind];
        }

        return [$loopback, $bind];
    }
}
