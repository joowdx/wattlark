<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use GMP;

/**
 * The prover side of SPAKE2+ on P-256 (RFC 9383), ported from tapo 0.13.0 tpap_spake2p.rs.
 * Byte-compatible with tests/Fixtures/tpap_vectors.json.
 */
final class TpapSpake2p
{
    public const string M = '02886e2f97ace46e55ba9dd7242579f2993b64e16ef3dcab95afd497333d8fa12f';

    public const string N = '03d8bbd6c639c62937b04d997f38c3770719c629d7014d49a24b4f98baa1292b49';

    /**
     * The password as the device holds it, by the transform extra_crypt names (Smart devices).
     *
     * @throws TapoError
     */
    public static function credential(#[\SensitiveParameter] string $password, mixed $extraCrypt): string
    {
        if ($extraCrypt === null) {
            throw TapoError::responseError('The device asks for no password transform (`extra_crypt`), which is not supported yet');
        }
        $params = is_array($extraCrypt) ? ($extraCrypt['params'] ?? null) : null;
        $kind = is_array($extraCrypt) ? ($extraCrypt['type'] ?? null) : null;
        $id = is_array($params) ? ($params['passwd_id'] ?? null) : null;

        if ($kind === 'password_shadow' && $id === 2) {
            return sha1($password);
        }
        if ($kind === 'password_shadow' && $id === 4) {
            return $password;
        }
        if ($kind === 'password_shadow' && $id === 5 && is_string($params['passwd_salt'] ?? null)) {
            $rounds = $params['passwd_rounds'] ?? null;

            return self::sha256Crypt($password, $params['passwd_salt'], is_int($rounds) && $rounds >= 0 && $rounds <= 0xFFFFFFFF ? $rounds : null);
        }

        throw TapoError::responseError('The device asks for a password transform that is not supported yet: '.self::serdeJson($extraCrypt));
    }

    /**
     * crypto.rs sha256_crypt(): crypt(3) `$5$`, with the salt cut to 16 characters and rounds
     * named only when not 5000.
     */
    public static function sha256Crypt(#[\SensitiveParameter] string $password, string $salt, ?int $rounds): string
    {
        $rounds ??= 5000;
        if ($rounds < 1000 || $rounds > 999_999_999) {
            throw TapoError::other("Invalid SHA-256-crypt rounds $rounds");
        }
        $salt = mb_strlen($salt) > 16 ? mb_substr($salt, 0, 16) : $salt;
        $setting = $rounds === 5000 ? '$5$'.$salt.'$' : '$5$rounds='.$rounds.'$'.$salt.'$';
        $hash = crypt($password, $setting);
        if (! str_starts_with($hash, '$5$')) {
            throw TapoError::other('SHA-256-crypt failed');
        }

        return $hash;
    }

    /** @return array{0: GMP, 1: GMP} w0 and w1 */
    public static function deriveW0W1(string $credential, string $salt, int $iterations): array
    {
        $key = hash_pbkdf2('sha256', $credential, $salt, $iterations, 80, true);

        return [self::scalarFromWide(substr($key, 0, 40)), self::scalarFromWide(substr($key, 40))];
    }

    /** Big-endian bytes reduced mod the group order (Scalar::from_uniform_bytes). */
    public static function scalarFromWide(string $bytes): GMP
    {
        return gmp_mod(P256::int($bytes), P256::order());
    }

    /** A uniformly random nonzero scalar (NonZeroScalar::generate_from_rng). */
    public static function randomScalar(): GMP
    {
        do {
            $k = self::scalarFromWide(random_bytes(48));
        } while (gmp_cmp($k, 0) === 0);

        return $k;
    }

    public static function context(string $userRandom, string $deviceRandom): string
    {
        return hash('sha256', 'PAKE V1'.$userRandom.$deviceRandom, true);
    }

    /** Each item after its length as 8 little-endian bytes. */
    public static function transcript(array $items): string
    {
        $out = '';
        foreach ($items as $item) {
            $out .= pack('P', strlen($item)).$item;
        }

        return $out;
    }

    /** @throws TapoError */
    public static function prove(
        #[\SensitiveParameter] string $credential,
        string $salt,
        int $iterations,
        string $userRandom,
        string $deviceRandom,
        string $deviceShare,
    ): TpapProof {
        [$w0, $w1] = self::deriveW0W1($credential, $salt, $iterations);

        return self::proveWith($w0, $w1, self::randomScalar(), self::context($userRandom, $deviceRandom), '', '', $deviceShare);
    }

    /** @throws TapoError */
    public static function proveWith(
        GMP $w0,
        GMP $w1,
        GMP $x,
        string $context,
        string $proverIdentity,
        string $verifierIdentity,
        string $verifierShare,
    ): TpapProof {
        $m = P256::decode(hex2bin(self::M));
        $n = P256::decode(hex2bin(self::N));

        $share = P256::add(P256::mul($x, P256::generator()), P256::mul($w0, $m));
        $y = P256::decode($verifierShare)
            ?? throw TapoError::responseError("The device's share (`dev_share`) is not a point on the P-256 curve");
        $unmasked = P256::add($y, P256::negate(P256::mul($w0, $n)));
        $z = P256::mul($x, $unmasked);
        $v = P256::mul($w1, $unmasked);
        if ($z === null || $v === null) {
            throw TapoError::responseError("The device's share (`dev_share`) leads to a key that is not secret");
        }

        $share = P256::encode($share);
        $y = P256::encode($y);
        $z = P256::encode($z);
        $v = P256::encode($v);
        $mainKey = hash('sha256', self::transcript([
            $context, $proverIdentity, $verifierIdentity, P256::encode($m), P256::encode($n),
            $share, $y, $z, $v, P256::scalarBytes($w0),
        ]), true);
        $confirmKeys = hash_hkdf('sha256', $mainKey, 64, 'ConfirmationKeys');
        $proverKey = substr($confirmKeys, 0, 32);

        return new TpapProof(
            share: $share,
            confirm: hash_hmac('sha256', $y, $proverKey, true),
            sharedKey: hash_hkdf('sha256', $mainKey, 32, 'SharedKey'),
            verifierConfirmKey: substr($confirmKeys, 32),
            proverConfirmKey: $proverKey,
            z: $z,
            v: $v,
            mainKey: $mainKey,
        );
    }

    /** serde_json's Display of a Value: keys sorted, nothing escaped that need not be. */
    public static function serdeJson(mixed $value): string
    {
        $sort = static function (mixed $v) use (&$sort): mixed {
            if (! is_array($v)) {
                return $v;
            }
            if (! array_is_list($v)) {
                ksort($v, SORT_STRING);
            }

            return array_map($sort, $v);
        };

        return (string) json_encode($sort($value), JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION);
    }
}
