<?php

declare(strict_types=1);

namespace App\Http\Middleware;

use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Marks API requests as wanting JSON, so every error Laravel itself raises renders as JSON. The
 * bodies come from App\Http\ApiError, registered as the renderer in bootstrap/app.php (exceptions
 * are rendered inside the pipeline, before a middleware could catch them).
 */
final class JsonErrors
{
    public function handle(Request $request, Closure $next): Response
    {
        $request->headers->set('Accept', 'application/json');

        return $next($request);
    }
}
