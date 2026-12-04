<?php

declare(strict_types=1);

namespace App\Http;

use App\Actions\Refusal;
use App\Secrets\Secret;
use Illuminate\Http\Request;
use JsonException;

/**
 * A request body read the way serde reads Rust's body structs (axum `Json`): the raw bytes, not
 * Laravel's input (TrimStrings and ConvertEmptyStringsToNull would change them). A missing
 * content type, bad JSON, a missing field or a wrong type is `400 invalid` without `fields`.
 * Unknown fields are ignored; an `Option` field may be missing or null.
 */
final readonly class JsonBody
{
    /** @param array<string, mixed> $fields */
    private function __construct(private array $fields) {}

    public static function of(Request $request): self
    {
        $type = strtolower((string) $request->headers->get('Content-Type'));
        $mime = trim(explode(';', $type)[0]);
        if ($mime !== 'application/json' && ! (str_starts_with($mime, 'application/') && str_ends_with($mime, '+json'))) {
            throw Refusal::malformed('Expected request with `Content-Type: application/json`');
        }
        try {
            $value = json_decode((string) $request->getContent(), false, 512, JSON_THROW_ON_ERROR | JSON_BIGINT_AS_STRING);
        } catch (JsonException) {
            throw Refusal::malformed('Failed to parse the request body as JSON');
        }
        if (! $value instanceof \stdClass) {
            throw self::type('a map');
        }

        return new self(get_object_vars($value));
    }

    public function string(string $name): string
    {
        return $this->optString($name) ?? throw self::missing($name);
    }

    public function optString(string $name): ?string
    {
        $v = $this->fields[$name] ?? null;
        if ($v !== null && ! is_string($v)) {
            throw self::type('a string', $name);
        }

        return $v;
    }

    public function secret(string $name): Secret
    {
        return new Secret($this->string($name));
    }

    public function int(string $name): int
    {
        return $this->optInt($name) ?? throw self::missing($name);
    }

    /** An i64 (`$unsigned`: a u64 that fits, as `timeout_s`). */
    public function optInt(string $name, bool $unsigned = false): ?int
    {
        $v = $this->fields[$name] ?? null;
        if ($v === null) {
            return null;
        }
        if (! is_int($v) || ($unsigned && $v < 0)) {
            throw self::type($unsigned ? 'u64' : 'i64', $name);
        }

        return $v;
    }

    public function optBool(string $name): ?bool
    {
        $v = $this->fields[$name] ?? null;
        if ($v !== null && ! is_bool($v)) {
            throw self::type('a boolean', $name);
        }

        return $v;
    }

    private static function missing(string $name): Refusal
    {
        return Refusal::malformed("Failed to deserialize the JSON body into the target type: missing field `$name`");
    }

    private static function type(string $expected, ?string $name = null): Refusal
    {
        $at = $name === null ? '' : "$name: ";

        return Refusal::malformed("Failed to deserialize the JSON body into the target type: {$at}invalid type, expected $expected");
    }
}
