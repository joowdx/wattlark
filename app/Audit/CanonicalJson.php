<?php

declare(strict_types=1);

namespace App\Audit;

use InvalidArgumentException;
use JsonException;
use stdClass;

/**
 * Byte-for-byte port of `wattlark_core::audit::canonical_json` (serde_json output with object
 * keys sorted bytewise and no whitespace). See compat.md section 2.
 *
 * Value model: JSON objects are `stdClass` (or a non-list PHP array), JSON arrays are list
 * arrays. An empty PHP array encodes as `[]`; pass `new stdClass` for `{}`.
 */
final class CanonicalJson
{
    /** serde_json's escape table: `"`, `\`, `\b \f \n \r \t`, `\u00xx` for other 0x00-0x1f. */
    private static ?array $escapes = null;

    /**
     * Parses JSON keeping objects as stdClass so `{}` and `[]` stay distinct.
     *
     * @throws JsonException when the text is not valid JSON
     */
    public static function decode(string $json): mixed
    {
        return json_decode($json, false, 512, JSON_THROW_ON_ERROR);
    }

    public static function encode(mixed $value): string
    {
        return match (true) {
            $value === null => 'null',
            $value === true => 'true',
            $value === false => 'false',
            is_int($value) => (string) $value,
            is_float($value) => self::float($value),
            is_string($value) => self::string($value),
            $value instanceof stdClass => self::object(get_object_vars($value)),
            is_array($value) => array_is_list($value) ? self::list($value) : self::object($value),
            default => throw new InvalidArgumentException('cannot canonicalise '.get_debug_type($value)),
        };
    }

    public static function string(string $s): string
    {
        if (! mb_check_encoding($s, 'UTF-8')) {
            throw new InvalidArgumentException('audit JSON strings must be valid UTF-8');
        }

        return '"'.strtr($s, self::$escapes ??= self::escapes()).'"';
    }

    /** @param array<array-key, mixed> $map */
    private static function object(array $map): string
    {
        $keys = array_map(strval(...), array_keys($map));
        usort($keys, strcmp(...));
        $parts = [];
        foreach ($keys as $k) {
            $parts[] = self::string($k).':'.self::encode($map[$k]);
        }

        return '{'.implode(',', $parts).'}';
    }

    /** @param list<mixed> $items */
    private static function list(array $items): string
    {
        return '['.implode(',', array_map(self::encode(...), $items)).']';
    }

    /**
     * Audit data has no floats; this only keeps verification from crashing on a stored one.
     * Matches serde_json for ordinary values (`1.0`, `0.5`), not for exponent forms.
     */
    private static function float(float $f): string
    {
        if (! is_finite($f)) {
            return 'null';
        }

        return json_encode($f, JSON_PRESERVE_ZERO_FRACTION | JSON_THROW_ON_ERROR);
    }

    /** @return array<string, string> */
    private static function escapes(): array
    {
        $map = ['"' => '\\"', '\\' => '\\\\', "\x08" => '\\b', "\x0c" => '\\f', "\n" => '\\n', "\r" => '\\r', "\t" => '\\t'];
        for ($c = 0; $c < 0x20; $c++) {
            $map[chr($c)] ??= sprintf('\\u%04x', $c);
        }

        return $map;
    }
}
