<?php

declare(strict_types=1);

namespace App\Actions;

use App\Audit\Verification;
use App\Store\Audit;
use App\Store\Store;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Log;

/**
 * Walks the audit chain and records the result under the cache key `audit_ok` (Rust
 * `AppState::audit_ok`). `wattlark:serve` runs it at startup; `GET /api/audit/verify` runs it on
 * request; the AuditOk middleware runs it when the key is missing.
 */
final readonly class VerifyAudit
{
    public const string CACHE_KEY = 'audit_ok';

    public function __construct(private Store $store) {}

    public function handle(): Verification
    {
        $v = Audit::verify($this->store->reader());
        Cache::forever(self::CACHE_KEY, $v->ok);
        if (! $v->ok) {
            Log::error('AUDIT CHAIN BROKEN', ['first_bad_seq' => $v->firstBadSeq]);
        }

        return $v;
    }

    /** The last result, verifying first if there is none. */
    public function ok(): bool
    {
        $ok = Cache::get(self::CACHE_KEY);

        return is_bool($ok) ? $ok : $this->handle()->ok;
    }
}
