<?php

declare(strict_types=1);

namespace App\Http\Controllers\Api;

use App\Actions\Refusal;
use App\Http\Controllers\Controller;
use App\Http\Middleware\OwnerSession;
use Illuminate\Http\Request;

abstract class ApiController extends Controller
{
    /** A path id as Rust's `ApiPath<i64>`: anything that is not an i64 is `404 not_found`. */
    protected static function id(string $raw): int
    {
        $n = filter_var($raw, FILTER_VALIDATE_INT);
        if ($n === false && preg_match('/^\+?0*([0-9]{1,19})$/', $raw, $m) === 1) {
            $n = filter_var($m[1], FILTER_VALIDATE_INT);
        }

        return is_int($n) ? $n : throw Refusal::notFound();
    }

    protected static function owner(Request $request): int
    {
        return OwnerSession::id($request);
    }
}
