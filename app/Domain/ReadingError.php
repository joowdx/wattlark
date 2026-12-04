<?php

declare(strict_types=1);

namespace App\Domain;

use InvalidArgumentException;

/**
 * Port of `ReadingError`. Rust's two variants become two named constructors: `power()` carries
 * the rejected value in $power, `field()` names the rejected field in $field.
 */
final class ReadingError extends InvalidArgumentException
{
    private function __construct(
        string $message,
        public readonly ?float $power = null,
        public readonly ?string $field = null,
    ) {
        parent::__construct($message);
    }

    public static function power(float $value): self
    {
        return new self('power must be a finite number ≥ 0, got '.self::display($value), power: $value);
    }

    /** @param 'voltage'|'current' $name */
    public static function field(string $name): self
    {
        return new self("{$name} must be a finite number ≥ 0", field: $name);
    }

    /** Rust's `Display` for f64: shortest round-trip digits, never exponent notation. */
    private static function display(float $v): string
    {
        if (is_nan($v)) {
            return 'NaN';
        }
        if (is_infinite($v)) {
            return $v > 0 ? 'inf' : '-inf';
        }
        [$mantissa, $exp] = array_pad(explode('E', var_export($v, true)), 2, '0');
        $sign = str_starts_with($mantissa, '-') ? '-' : '';
        [$int, $frac] = array_pad(explode('.', ltrim($mantissa, '-')), 2, '');
        $frac = rtrim($frac, '0');
        $digits = $int.$frac;
        $point = strlen($int) + (int) $exp;
        if ($point <= 0) {
            $out = '0.'.str_repeat('0', -$point).$digits;
        } elseif ($point >= strlen($digits)) {
            $out = $digits.str_repeat('0', $point - strlen($digits));
        } else {
            $out = substr($digits, 0, $point).'.'.substr($digits, $point);
        }

        return $sign.$out;
    }
}
