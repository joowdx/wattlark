<?php

use App\Drivers\Tapo\KlapCipher;
use App\Drivers\Tapo\KlapTransport;
use App\Drivers\Tapo\TapoError;
use App\Drivers\Tapo\TapoErrorKind;
use Tests\Support\Constants;

require_once __DIR__.'/helpers.php';

test('the vectors use the fixed test credentials', function () {
    expect(klapVectors()['credentials'])->toBe([
        'login' => Constants::TAPO_LOGIN,
        'password' => Constants::TAPO_PASSWORD,
    ]);
});

test('auth hash is sha256(sha1(login) . sha1(password))', function () {
    expect(bin2hex(KlapCipher::authHash(Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD)))
        ->toBe(klapVectors()['klap']['auth_hash']);
});

test('handshake1 hash and handshake2 payload match the crate', function () {
    $k = klapVectors()['klap'];
    [$local, $remote, $auth] = [hex2bin($k['local_seed']), hex2bin($k['remote_seed']), hex2bin($k['auth_hash'])];

    expect(bin2hex(KlapCipher::handshake1Hash($local, $remote, $auth)))->toBe($k['handshake1_server_hash'])
        ->and(bin2hex(KlapCipher::handshake2Payload($local, $remote, $auth)))->toBe($k['handshake2_payload'])
        ->and($k['handshake1_response'])->toBe($k['remote_seed'].$k['handshake1_server_hash']);
});

test('derived key, iv, sig and seq match the crate', function () {
    $k = klapVectors()['klap'];
    $c = cipherFromVectors();

    expect(bin2hex($c->key))->toBe($k['key'])
        ->and(bin2hex($c->iv))->toBe($k['iv'])
        ->and(bin2hex($c->sig))->toBe($k['sig'])
        ->and($c->seq())->toBe($k['seq']);
});

test('requests encrypt to the crate bytes with an incrementing seq', function () {
    $c = cipherFromVectors();
    foreach (klapVectors()['klap']['exchanges'] as $x) {
        [$body, $seq] = $c->encrypt($x['request_plain']);
        expect($seq)->toBe($x['seq'])
            ->and(bin2hex($body))->toBe($x['request_body'])
            ->and(KlapTransport::requestPath($seq))->toBe($x['path']);
    }
});

test('responses decrypt to the device JSON', function () {
    $c = cipherFromVectors();
    foreach (klapVectors()['klap']['exchanges'] as $x) {
        expect($c->decrypt($x['seq'], hex2bin($x['response_body'])))->toBe($x['response_plain'])
            ->and(bin2hex($c->encryptAt($x['seq'], $x['response_plain'])))->toBe($x['response_body']);
    }
});

test('request JSON is what serde writes for the two calls', function () {
    $x = klapVectors()['klap']['exchanges'];

    expect(KlapTransport::requestJson(KlapTransport::GET_DEVICE_INFO))->toBe($x[0]['request_plain'])
        ->and(KlapTransport::requestJson(KlapTransport::GET_ENERGY_METER_DATA))->toBe($x[1]['request_plain'])
        ->and(klapVectors()['crate_check']['request_plains'])->toBe([$x[0]['request_plain'], $x[1]['request_plain']]);
});

test('seq is an i32 that wraps and is big-endian in the IV', function () {
    $w = klapVectors()['klap']['seq_wrap'];
    $c = cipherFromVectors();

    expect(KlapCipher::wrappingIncrement($w['from']))->toBe($w['next'])
        ->and(bin2hex($c->ivSeq(PHP_INT_MAX >> 32)))->toBe($w['iv_seq_max'])
        ->and(bin2hex($c->ivSeq($w['next'])))->toBe($w['iv_seq_min'])
        ->and(bin2hex($c->ivSeq(-1)))->toBe($w['iv_seq_minus_one']);
});

test('a response shorter than its signature is an error, as in the crate', function () {
    expect(fn () => cipherFromVectors()->decrypt(1, str_repeat("\0", 31)))
        ->toThrow(TapoError::class, 'Response of 31 bytes is shorter than its 32-byte signature');
});

test('a response under another key fails to decrypt', function () {
    $x = klapVectors()['klap']['exchanges'][0];
    $other = new KlapCipher(str_repeat("\1", 16), str_repeat("\2", 16), str_repeat("\3", 32));

    expect(fn () => $other->decrypt($x['seq'], hex2bin($x['response_body'])))
        ->toThrow(TapoError::class, 'Decryption error: Error');
});

test('the session cookie is TP_SESSIONID=value from Set-Cookie', function () {
    $k = klapVectors()['klap'];

    expect(KlapTransport::sessionCookie(['other=1', $k['set_cookie']]))->toBe($k['cookie'])
        ->and(klapVectors()['crate_check']['handshake2_cookie'])->toBe($k['cookie']);
    expect(fn () => KlapTransport::sessionCookie(['other=1']))
        ->toThrow(TapoError::class, 'Response error: TP_SESSIONID cookie not found in response');
});

test('the TPAP discover request and answers are read as the crate reads them', function () {
    $t = klapVectors()['tpap_discover'];

    expect(KlapTransport::tpapDiscoverJson())->toBe($t['request'])
        ->and(KlapTransport::announcesTpap($t['klap_answer']))->toBeFalse()
        ->and(KlapTransport::announcesTpap($t['tpap_answer']))->toBeTrue()
        ->and(KlapTransport::announcesTpap(null))->toBeFalse()
        ->and(KlapTransport::announcesTpap(['error_code' => -1008]))->toBeFalse()
        ->and(KlapTransport::announcesTpap(['error_code' => 0, 'result' => ['tpap' => 'x']]))->toBeFalse();

    try {
        KlapTransport::announcesTpap(['error_code' => -2101]);
        $this->fail('expected the locked-device error');
    } catch (TapoError $e) {
        expect($e->kind)->toBe(TapoErrorKind::Unauthorized)
            ->and($e->subKind)->toBe('TPAP_AUTH_ATTEMPTS_LIMIT');
    }
});

test('device error codes are classified as validate_response does', function () {
    $kind = fn (int $code) => TapoError::fromErrorCode($code);

    expect($kind(-1501)->kind)->toBe(TapoErrorKind::Unauthorized)
        ->and($kind(-1501)->subKind)->toBe('LOGIN')
        ->and($kind(9999)->kind)->toBe(TapoErrorKind::Unauthorized)
        ->and($kind(9999)->subKind)->toBe('SESSION_TIMEOUT')
        ->and($kind(-2203)->subKind)->toBe('TPAP_CREDENTIALS')
        ->and($kind(-1008)->getMessage())->toBe('Device error -1008: PARAMS')
        ->and($kind(1003)->getMessage())->toBe('Device error 1003: UNKNOWN')
        ->and($kind(-1)->getMessage())->toBe('Device error -1: UNKNOWN');
});
