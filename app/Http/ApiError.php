<?php

declare(strict_types=1);

namespace App\Http;

use App\Actions\Refusal;
use App\Actions\RefusalKind;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\MethodNotAllowedHttpException;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;
use Throwable;

/**
 * Error bodies of the JSON API (Rust `ApiError`): `{"error","fields"?,"message"}`, keys sorted.
 * Registered as the exception renderer for `api/*` in bootstrap/app.php. Anything unexpected is a
 * bare `500 internal`: no exception text reaches the client.
 */
final class ApiError
{
    public static function render(Throwable $e, Request $request): ?Response
    {
        if (! $request->is('api', 'api/*')) {
            return null;
        }

        return match (true) {
            $e instanceof Refusal => self::refusal($e),
            $e instanceof NotFoundHttpException => self::body(404, 'not_found', 'not found'),
            $e instanceof MethodNotAllowedHttpException => self::body(405, 'method_not_allowed', 'method not allowed'),
            default => self::body(500, 'internal', 'internal error'),
        };
    }

    public static function refusal(Refusal $r): Response
    {
        return self::body(self::status($r->kind), $r->error, $r->getMessage(), $r->field);
    }

    public static function status(RefusalKind $kind): int
    {
        return match ($kind) {
            RefusalKind::Invalid => 400,
            RefusalKind::NotFound => 404,
            RefusalKind::Conflict => 409,
            RefusalKind::Unprocessable => 422,
            RefusalKind::RateLimited => 429,
            RefusalKind::BadCredentials, RefusalKind::Unauthenticated => 401,
            RefusalKind::NotLocal => 403,
            RefusalKind::AuditBroken => 503,
            RefusalKind::Upstream => 502,
        };
    }

    public static function body(int $status, string $error, string $message, ?string $field = null): Response
    {
        $body = ['error' => $error, 'message' => $message];
        if ($field !== null) {
            $body['fields'] = [$field => $message];
        }

        return ApiResponse::sorted($body, $status);
    }
}
