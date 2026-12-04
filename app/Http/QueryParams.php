<?php

declare(strict_types=1);

namespace App\Http;

use App\Actions\Refusal;
use Illuminate\Http\Request;

/**
 * The query string as axum's `Query<HashMap<String, String>>` sees it: raw (no trimming or
 * empty-to-null), form-decoded, the last value of a repeated key winning. Integers parse as
 * Rust's `i64::from_str` (an optional sign, digits only).
 */
final readonly class QueryParams
{
    /** @param array<string, string> $params */
    private function __construct(private array $params) {}

    public static function of(Request $request): self
    {
        $params = [];
        $qs = (string) $request->server->get('QUERY_STRING', '');
        foreach ($qs === '' ? [] : explode('&', $qs) as $pair) {
            if ($pair === '') {
                continue;
            }
            [$k, $v] = array_pad(explode('=', $pair, 2), 2, '');
            $params[urldecode($k)] = urldecode($v);
        }

        return new self($params);
    }

    public function get(string $name): ?string
    {
        return $this->params[$name] ?? null;
    }

    /** Rust `events::int`. */
    public function int(string $name): ?int
    {
        $v = $this->params[$name] ?? null;
        if ($v === null) {
            return null;
        }
        if (preg_match('/^([+-]?)0*([0-9]+)$/', $v, $m) !== 1) {
            throw Refusal::invalid($name, 'not an integer');
        }
        $limit = $m[1] === '-' ? '9223372036854775808' : '9223372036854775807';
        if (strlen($m[2]) > 19 || (strlen($m[2]) === 19 && strcmp($m[2], $limit) > 0)) {
            throw Refusal::invalid($name, 'not an integer');
        }
        $n = $m[1] === '-' ? (int) ('-'.$m[2]) : (int) $m[2];

        return $n;
    }

    /** Rust `events::required`. */
    public function required(string $name): int
    {
        return $this->int($name) ?? throw Refusal::invalid($name, 'required');
    }
}
