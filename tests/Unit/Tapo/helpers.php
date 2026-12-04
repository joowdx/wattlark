<?php

use App\Drivers\Tapo\KlapCipher;

/** tests/Fixtures/klap_vectors.json, made from tapo 0.13 by a one-off generator (in git history at aab24d1). */
function klapVectors(): array
{
    static $v = null;

    return $v ??= json_decode(file_get_contents(__DIR__.'/../../Fixtures/klap_vectors.json'), true, flags: JSON_THROW_ON_ERROR);
}

function cipherFromVectors(): KlapCipher
{
    $k = klapVectors()['klap'];

    return new KlapCipher(hex2bin($k['local_seed']), hex2bin($k['remote_seed']), hex2bin($k['auth_hash']));
}

/** tests/Fixtures/tpap_vectors.json, made from tapo 0.13 by a one-off generator kept out of the repository. */
function tpapVectors(): array
{
    static $v = null;

    return $v ??= json_decode(file_get_contents(__DIR__.'/../../Fixtures/tpap_vectors.json'), true, flags: JSON_THROW_ON_ERROR);
}
