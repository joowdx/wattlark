<?php

declare(strict_types=1);

namespace App\Http;

use App\Actions\Refusal;
use App\Support\Labels;
use Illuminate\Auth\AuthenticationException;
use Illuminate\Http\Exceptions\HttpResponseException;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\AccessDeniedHttpException;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;
use Throwable;

/**
 * Errors of the owner screens (contracts/ui-pages.md Conventions). A refused write goes back with
 * `errors` (`_code` is the 001 error code) and its input without passwords; anything else is the
 * Inertia `Error` page with its status. The JSON API is left to ApiError.
 */
final class WebError
{
    /** Fields never kept as old input (research R10). */
    public const array SECRET_FIELDS = ['password', 'password_confirmation', 'current_password'];

    public static function render(Throwable $e, Request $request): ?Response
    {
        if ($request->is('api', 'api/*')) {
            return null;
        }

        return match (true) {
            $e instanceof Refusal => self::refusal($e, $request),
            $e instanceof ValidationException,
            $e instanceof HttpResponseException,
            $e instanceof AuthenticationException => null,
            $e instanceof HttpExceptionInterface => self::page($e->getStatusCode(), self::message($e), $request),
            config('app.debug') => null,
            default => self::page(500, Labels::error('internal'), $request),
        };
    }

    private static function refusal(Refusal $r, Request $request): Response
    {
        if (in_array($request->getMethod(), ['GET', 'HEAD'], true)) {
            return self::page(ApiError::status($r->kind), Labels::error($r->error), $request);
        }

        return self::back($r, $request);
    }

    /**
     * A refused write: `303` back to the form with `errors` and the old input without secrets.
     * `$extra` adds or overrides keys of `errors`, such as the row a refusal belongs to.
     *
     * @param  array<string, string>  $extra
     */
    public static function back(Refusal $r, Request $request, array $extra = []): Response
    {
        $errors = $r->field === null ? [] : [$r->field => $r->getMessage()];
        if ($r->field === null) {
            // A refusal of the whole form (a conflict, sign-in failed): the plain-word sentence.
            $errors['_form'] = Labels::error($r->error);
        }
        $errors['_code'] = $r->error;
        $errors = $extra + $errors;

        return redirect()->back(303)
            ->withErrors($errors)
            ->withInput($request->except(self::SECRET_FIELDS));
    }

    private static function message(HttpExceptionInterface $e): string
    {
        return match ($e->getStatusCode()) {
            // OriginCheck's message; a bare abort(403) has none.
            403 => $e instanceof AccessDeniedHttpException && $e->getMessage() !== '' ? $e->getMessage() : 'That action was refused.',
            404 => 'That page does not exist.',
            405 => Labels::error('method_not_allowed'),
            429 => Labels::error('rate_limited'),
            default => $e->getStatusCode() >= 500 ? Labels::error('internal') : 'The server refused the request.',
        };
    }

    /** The `Error` component with `status` and `message`, answered with that status. */
    public static function page(int $status, string $message, Request $request): Response
    {
        if ($status >= 500) {
            // Shared props may be what failed; the error page does not need them.
            Inertia::flushShared();
        }

        return Inertia::render('Error', ['status' => $status, 'message' => $message])
            ->toResponse($request)
            ->setStatusCode($status);
    }
}
