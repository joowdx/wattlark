<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use GMP;

/**
 * The NIST P-256 curve on GMP, as much of it as SPAKE2+ needs: affine points as [x, y], null
 * for the identity. Not constant-time; the TPAP secrets it handles live for one login.
 */
final class P256
{
    public const string P_HEX = 'ffffffff00000001000000000000000000000000ffffffffffffffffffffffff';

    /** The order of the group. */
    public const string N_HEX = 'ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551';

    private const string B_HEX = '5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b';

    private const string GX_HEX = '6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296';

    private const string GY_HEX = '4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5';

    /** @return array{0: GMP, 1: GMP} */
    public static function generator(): array
    {
        return [gmp_init(self::GX_HEX, 16), gmp_init(self::GY_HEX, 16)];
    }

    public static function order(): GMP
    {
        return gmp_init(self::N_HEX, 16);
    }

    /**
     * PublicKey::from_sec1_bytes(): a compressed or uncompressed point of the curve; null for
     * anything else, the identity included.
     *
     * @return array{0: GMP, 1: GMP}|null
     */
    public static function decode(string $bytes): ?array
    {
        $p = self::p();
        $tag = $bytes === '' ? -1 : ord($bytes[0]);
        if ($tag === 4 && strlen($bytes) === 65) {
            $x = self::int(substr($bytes, 1, 32));
            $y = self::int(substr($bytes, 33, 32));
        } elseif (($tag === 2 || $tag === 3) && strlen($bytes) === 33) {
            $x = self::int(substr($bytes, 1, 32));
            if (gmp_cmp($x, $p) >= 0) {
                return null;
            }
            // p = 3 mod 4, so a square root is rhs^((p+1)/4).
            $y = gmp_powm(self::rhs($x), gmp_div_q($p + 1, 4), $p);
            if (gmp_intval(gmp_and($y, 1)) !== ($tag & 1)) {
                $y = gmp_mod(-$y, $p);
            }
        } else {
            return null;
        }
        if (gmp_cmp($x, $p) >= 0 || gmp_cmp($y, $p) >= 0 || gmp_cmp(gmp_powm($y, 2, $p), self::rhs($x)) !== 0) {
            return null;
        }

        return [$x, $y];
    }

    /** The uncompressed SEC1 encoding; the identity is the single byte 0x00. */
    public static function encode(?array $point): string
    {
        return $point === null ? "\0" : "\x04".self::bytes($point[0]).self::bytes($point[1]);
    }

    public static function add(?array $a, ?array $b): ?array
    {
        if ($a === null) {
            return $b;
        }
        if ($b === null) {
            return $a;
        }
        $p = self::p();
        [$x1, $y1] = $a;
        [$x2, $y2] = $b;
        if (gmp_cmp($x1, $x2) === 0) {
            if (gmp_cmp(gmp_mod($y1 + $y2, $p), 0) === 0) {
                return null;
            }
            // Doubling, with a = -3.
            $l = gmp_mod((3 * $x1 * $x1 - 3) * gmp_invert(gmp_mod(2 * $y1, $p), $p), $p);
        } else {
            $l = gmp_mod(($y2 - $y1) * gmp_invert(gmp_mod($x2 - $x1, $p), $p), $p);
        }
        $x3 = gmp_mod($l * $l - $x1 - $x2, $p);

        return [$x3, gmp_mod($l * ($x1 - $x3) - $y1, $p)];
    }

    public static function negate(?array $point): ?array
    {
        return $point === null ? null : [$point[0], gmp_mod(-$point[1], self::p())];
    }

    /** k * point, by double-and-add. */
    public static function mul(GMP $k, ?array $point): ?array
    {
        $k = gmp_mod($k, self::order());
        $result = null;
        for ($i = gmp_strval($k, 2), $n = strlen($i), $j = 0; $j < $n; $j++) {
            $result = self::add($result, $result);
            if ($i[$j] === '1') {
                $result = self::add($result, $point);
            }
        }

        return $result;
    }

    /** A scalar as 32 big-endian bytes (Scalar::to_bytes). */
    public static function scalarBytes(GMP $k): string
    {
        return self::bytes($k);
    }

    public static function int(string $bytes): GMP
    {
        return $bytes === '' ? gmp_init(0) : gmp_import($bytes);
    }

    private static function bytes(GMP $n): string
    {
        return str_pad(gmp_cmp($n, 0) === 0 ? '' : gmp_export($n), 32, "\0", STR_PAD_LEFT);
    }

    private static function rhs(GMP $x): GMP
    {
        $p = self::p();

        return gmp_mod($x * $x * $x - 3 * $x + gmp_init(self::B_HEX, 16), $p);
    }

    private static function p(): GMP
    {
        static $p = null;

        return $p ??= gmp_init(self::P_HEX, 16);
    }
}
