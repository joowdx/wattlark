<?php

declare(strict_types=1);

namespace App\Http;

use App\Audit\CanonicalJson;
use Illuminate\Http\Response;

/**
 * JSON bodies byte-compatible with serde_json (compat.md §10): `sorted()` for what Rust built with
 * `json!` (a BTreeMap, so keys sorted), `ordered()` for a struct serialized directly (declaration
 * order, as the arrays from Present are built). Floats keep `.0`; slashes and non-ASCII stay as
 * they are.
 */
final class ApiResponse
{
    public const int FLAGS = JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_LINE_TERMINATORS
        | JSON_PRESERVE_ZERO_FRACTION | JSON_THROW_ON_ERROR;

    public static function sorted(mixed $value, int $status = 200, array $headers = []): Response
    {
        return self::raw(CanonicalJson::encode($value), $status, $headers);
    }

    public static function ordered(mixed $value, int $status = 200, array $headers = []): Response
    {
        return self::raw(json_encode($value, self::FLAGS), $status, $headers);
    }

    public static function raw(string $json, int $status = 200, array $headers = []): Response
    {
        return new Response($json, $status, ['Content-Type' => 'application/json'] + $headers);
    }
}
