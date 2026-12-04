<?php

declare(strict_types=1);

namespace App\Http\Middleware;

use App\Actions\Refusal;
use App\Actions\VerifyAudit;
use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Refuses configuration writes with `503 audit_broken` while the audit chain is known to be
 * broken (Rust `require_audit_ok`). The result lives in the cache key `audit_ok`; when it is
 * missing the chain is verified now.
 */
final readonly class AuditOk
{
    public function __construct(private VerifyAudit $verify) {}

    public function handle(Request $request, Closure $next): Response
    {
        if (! $this->verify->ok()) {
            throw Refusal::auditBroken();
        }

        return $next($request);
    }
}
