<?php

use App\Actions\Refusal;
use App\Http\ApiError;
use App\Http\Middleware\HandleInertiaRequests;
use App\Http\Middleware\JsonErrors;
use App\Http\Middleware\OriginCheck;
use App\Http\Middleware\OwnerSession;
use App\Http\Middleware\SecurityHeaders;
use App\Http\WebError;
use Illuminate\Database\QueryException;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Configuration\Exceptions;
use Illuminate\Foundation\Configuration\Middleware;
use Illuminate\Http\Request;
use Illuminate\Routing\Middleware\SubstituteBindings;
use Illuminate\Session\Middleware\StartSession;
use Illuminate\View\Middleware\ShareErrorsFromSession;

// Runtime files live in the data directory, next to the database (data-model.md "Flash session"),
// never inside the application tree, which is read-only inside the static binary.
$storage = $_ENV['LARAVEL_STORAGE_PATH'] ?? getenv('LARAVEL_STORAGE_PATH') ?: null;
if ($storage === null) {
    $db = getenv('WATTLARK_DB') ?: 'data/wattlark.db';
    $dir = dirname($db);
    if (! str_starts_with($dir, '/')) {
        $dir = getcwd().'/'.$dir;
    }
    $storage = $dir.'/storage';
}
foreach (['app', 'framework/cache/data', 'framework/sessions', 'framework/views', 'logs'] as $sub) {
    if (! is_dir($storage.'/'.$sub)) {
        @mkdir($storage.'/'.$sub, 0700, true);
    }
}

return Application::configure(basePath: dirname(__DIR__))
    ->withRouting(
        web: __DIR__.'/../routes/web.php',
        api: __DIR__.'/../routes/api.php',
        commands: __DIR__.'/../routes/console.php',
    )
    ->withMiddleware(function (Middleware $middleware): void {
        $middleware->prependToGroup('api', JsonErrors::class);
        $middleware->alias(['origin' => OriginCheck::class, 'owner' => OwnerSession::class]);
        // Every response outside the JSON API, including error pages of unknown addresses.
        $middleware->append(SecurityHeaders::class);
        // The owner screens (research R10): the `wl_flash` session for errors, old input and one
        // message, and the Rust CSRF rule. No EncryptCookies (no APP_KEY; the cookie is a bare
        // id) and no token CSRF. Routes add `owner:web` for the owner session.
        $middleware->group('web', [
            StartSession::class,
            ShareErrorsFromSession::class,
            OriginCheck::class.':web',
            SubstituteBindings::class,
            HandleInertiaRequests::class,
        ]);
    })
    ->withExceptions(function (Exceptions $exceptions): void {
        $exceptions->shouldRenderJsonWhen(
            fn (Request $request) => $request->is('api/*') || ($request->expectsJson() && ! $request->hasHeader('X-Inertia')),
        );
        // JSON API errors (Rust `ApiError`), then the owner screens' (refusals back to the form,
        // the Inertia `Error` page otherwise); a refusal is an answer, not a fault to report.
        $exceptions->render(fn (Throwable $e, Request $request) => ApiError::render($e, $request) ?? WebError::render($e, $request));
        $exceptions->dontReport([Refusal::class]);
        $exceptions->dontFlash(WebError::SECRET_FIELDS);
        // A query exception's message carries its bindings (sealed passwords, token hashes):
        // log only the driver's message, as Rust logs the sqlx error.
        $exceptions->report(function (QueryException $e): false {
            logger()->error('database error', ['error' => $e->getPrevious()?->getMessage() ?? 'query failed']);

            return false;
        });
    })->create()
    ->useStoragePath($storage);
