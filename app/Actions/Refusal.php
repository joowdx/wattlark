<?php

declare(strict_types=1);

namespace App\Actions;

use RuntimeException;

/**
 * A typed refusal from an action (Rust `ApiError` without the HTTP status). `error` is the
 * stable code (`invalid`, `name_taken`, …), `field` names the offending input of an `invalid`
 * refusal, and the message never carries a secret.
 */
final class Refusal extends RuntimeException
{
    public function __construct(
        public readonly RefusalKind $kind,
        public readonly string $error,
        string $message,
        public readonly ?string $field = null,
    ) {
        parent::__construct($message);
    }

    /** A field rule failed: `400 {"error":"invalid","fields":{field: message}}`. */
    public static function invalid(string $field, string $message): self
    {
        return new self(RefusalKind::Invalid, 'invalid', $message, $field);
    }

    /** The body or query does not parse: `400 invalid` without `fields`. */
    public static function malformed(string $message): self
    {
        return new self(RefusalKind::Invalid, 'invalid', $message);
    }

    public static function notFound(): self
    {
        return new self(RefusalKind::NotFound, 'not_found', 'not found');
    }

    public static function conflict(string $error, string $message): self
    {
        return new self(RefusalKind::Conflict, $error, $message);
    }

    public static function unprocessable(string $error, string $message): self
    {
        return new self(RefusalKind::Unprocessable, $error, $message);
    }

    public static function upstream(string $error, string $message): self
    {
        return new self(RefusalKind::Upstream, $error, $message);
    }

    public static function rateLimited(): self
    {
        return new self(RefusalKind::RateLimited, 'rate_limited', 'too many failed logins; wait a minute');
    }

    public static function badCredentials(): self
    {
        return new self(RefusalKind::BadCredentials, 'bad_credentials', 'wrong login or password');
    }

    public static function unauthenticated(): self
    {
        return new self(RefusalKind::Unauthenticated, 'unauthenticated', 'log in first');
    }

    public static function notLocal(): self
    {
        return new self(RefusalKind::NotLocal, 'not_local', 'setup is only allowed from the server machine');
    }

    public static function auditBroken(): self
    {
        return new self(RefusalKind::AuditBroken, 'audit_broken', 'the audit log failed verification; configuration changes are refused');
    }
}
