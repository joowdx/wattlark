<?php

use Illuminate\Foundation\Application;
use Illuminate\Foundation\Configuration\Exceptions;
use Illuminate\Foundation\Configuration\Middleware;
use Illuminate\Http\Request;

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
        commands: __DIR__.'/../routes/console.php',
    )
    ->withMiddleware(function (Middleware $middleware): void {
        //
    })
    ->withExceptions(function (Exceptions $exceptions): void {
        $exceptions->shouldRenderJsonWhen(
            fn (Request $request) => $request->is('api/*') || $request->expectsJson(),
        );
    })->create()
    ->useStoragePath($storage);
