<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\FreeSpace;
use App\Actions\Refusal;
use App\Actions\StorageEstimate;
use App\Actions\VerifyAudit;
use App\Clock\Clock;
use App\Http\ApiResponse;
use App\Http\Present;
use App\Http\QueryParams;
use App\Store\Audit;
use App\Store\Store;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/** Rust `api::system`: health (no session needed), the audit list and its verification. */
final class SystemController extends ApiController
{
    public const int MAX_LIMIT = 500;

    public const int DEFAULT_LIMIT = 100;

    /** No shop names, ids or counts: only `ok`, the storage estimate and `audit_ok`. */
    public function health(Store $store, FreeSpace $free, Clock $clock, VerifyAudit $verify): Response
    {
        return ApiResponse::sorted([
            'ok' => true,
            'storage' => StorageEstimate::estimate($store->reader(), $free, $clock->wallMs()),
            'audit_ok' => $verify->ok(),
        ]);
    }

    public function audit(Request $request, Store $store): Response
    {
        $q = QueryParams::of($request);
        $limit = $q->int('limit') ?? self::DEFAULT_LIMIT;
        if ($limit < 1 || $limit > self::MAX_LIMIT) {
            throw Refusal::invalid('limit', 'must be 1 to 500');
        }
        $before = $q->int('before_seq');

        return ApiResponse::ordered(Present::all(Present::audit(...), Audit::list($store->reader(), $limit, $before)));
    }

    public function verify(VerifyAudit $verify): Response
    {
        $v = $verify->handle();

        return ApiResponse::sorted($v->ok
            ? ['ok' => true, 'entries' => $v->entries]
            : ['ok' => false, 'first_bad_seq' => $v->firstBadSeq]);
    }
}
