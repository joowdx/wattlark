<?php

use Amp\NullCancellation;
use App\Drivers\Credentials;
use App\Drivers\DriverConfig;
use App\Drivers\DriverError;
use App\Drivers\DriverErrorKind;
use App\Drivers\Tapo\DiscoveryPacket;
use App\Drivers\Tapo\P256;
use App\Drivers\Tapo\TapoError;
use App\Drivers\Tapo\TapoErrorKind;
use App\Drivers\Tapo\TapoP110Driver;
use App\Drivers\Tapo\TapoProtocol;
use App\Drivers\Tapo\TpapCipher;
use App\Drivers\Tapo\TpapInfo;
use App\Drivers\Tapo\TpapSpake2p;
use App\Drivers\Tapo\TpapTransport;
use Tests\Support\Constants;
use Tests\Unit\Tapo\FakeKlapPlug;
use Tests\Unit\Tapo\FakeTpapPlug;

require_once __DIR__.'/helpers.php';

function tpapCredentials(string $password = Constants::TAPO_PASSWORD): Credentials
{
    return new Credentials(Constants::TAPO_LOGIN, $password);
}

function tpapScalar(string $hex): GMP
{
    return TpapSpake2p::scalarFromWide(hex2bin($hex));
}

test('the TPAP vectors use the fixed test credentials', function () {
    expect(tpapVectors()['credentials'])->toBe(['login' => Constants::TAPO_LOGIN, 'password' => Constants::TAPO_PASSWORD]);
});

// ----- P-256 and SPAKE2+ (tpap_spake2p.rs)

test('M and N decode to points of the curve and encode back', function () {
    $s = tpapVectors()['spake2p'];
    $m = P256::decode(hex2bin($s['m']));
    $n = P256::decode(hex2bin($s['n']));

    expect(TpapSpake2p::M)->toBe($s['m'])
        ->and(TpapSpake2p::N)->toBe($s['n'])
        ->and($m)->not->toBeNull()
        ->and($n)->not->toBeNull()
        ->and(P256::decode(P256::encode($m)))->toEqual($m)
        ->and(strlen(P256::encode($n)))->toBe(65)
        ->and(P256::mul(gmp_init(P256::N_HEX, 16), P256::generator()))->toBeNull()
        ->and(P256::add($m, P256::negate($m)))->toBeNull();
});

test('a share that is not a point of the curve is turned down', function () {
    expect(P256::decode("\x04".str_repeat("\x01", 64)))->toBeNull()
        ->and(P256::decode("\x00"))->toBeNull()
        ->and(P256::decode(''))->toBeNull()
        ->and(P256::decode("\x02".str_repeat("\xff", 32)))->toBeNull()
        ->and(P256::decode("\x05".str_repeat("\x01", 32)))->toBeNull();
});

test('wide values reduce to scalars as from_uniform_bytes does', function () {
    foreach (tpapVectors()['spake2p']['scalar_reductions'] as $r) {
        expect(bin2hex(P256::scalarBytes(TpapSpake2p::scalarFromWide(hex2bin($r['wide'])))))->toBe($r['scalar']);
    }
});

test('w0 and w1 come from PBKDF2 of the credential', function () {
    $w = tpapVectors()['spake2p']['w0_w1'];
    [$w0, $w1] = TpapSpake2p::deriveW0W1($w['credential'], hex2bin($w['salt']), $w['iterations']);

    expect(bin2hex(P256::scalarBytes($w0)))->toBe($w['w0'])
        ->and(bin2hex(P256::scalarBytes($w1)))->toBe($w['w1']);
});

test('the credential is the password under the transform extra_crypt names', function () {
    foreach (tpapVectors()['spake2p']['credentials'] as $c) {
        expect(TpapSpake2p::credential($c['password'], $c['extra_crypt']))->toBe($c['credential']);
    }
});

test('a missing or unknown password transform is a response error', function () {
    expect(fn () => TpapSpake2p::credential('x', null))
        ->toThrow(TapoError::class, 'Response error: The device asks for no password transform (`extra_crypt`), which is not supported yet')
        ->and(fn () => TpapSpake2p::credential('x', ['type' => 'password_shadow', 'params' => ['passwd_id' => 3]]))
        ->toThrow(TapoError::class, 'Response error: The device asks for a password transform that is not supported yet: {"params":{"passwd_id":3},"type":"password_shadow"}')
        ->and(fn () => TpapSpake2p::credential('x', ['params' => ['passwd_id' => 5], 'type' => 'password_shadow']))
        ->toThrow(TapoError::class, 'not supported yet: {"params":{"passwd_id":5},"type":"password_shadow"}');
});

test('the prover matches the RFC 9383 P-256 vector', function () {
    $r = tpapVectors()['spake2p']['rfc9383'];
    $p = TpapSpake2p::proveWith(tpapScalar($r['w0']), tpapScalar($r['w1']), tpapScalar($r['x']), hex2bin($r['context']),
        hex2bin($r['prover_identity']), hex2bin($r['verifier_identity']), hex2bin($r['verifier_share']));

    expect(bin2hex($p->share))->toBe($r['share'])
        ->and(bin2hex($p->z))->toBe($r['z'])
        ->and(bin2hex($p->v))->toBe($r['v'])
        ->and(bin2hex($p->mainKey))->toBe($r['main_key'])
        ->and(bin2hex($p->proverConfirmKey))->toBe($r['prover_confirm_key'])
        ->and(bin2hex($p->verifierConfirmKey))->toBe($r['verifier_confirm_key'])
        ->and(bin2hex($p->confirm))->toBe($r['confirm'])
        ->and(bin2hex($p->sharedKey))->toBe($r['shared_key'])
        ->and($p->verify(hex2bin($r['verifier_confirm'])))->toBeTrue()
        ->and($p->verify(str_repeat("\0", 32)))->toBeFalse();
});

test('a full handshake with fixed randomness matches the crate', function () {
    $h = tpapVectors()['handshake'];
    $credential = TpapSpake2p::credential(Constants::TAPO_PASSWORD, $h['extra_crypt']);
    [$w0, $w1] = TpapSpake2p::deriveW0W1($credential, hex2bin($h['salt']), $h['iterations']);
    $context = TpapSpake2p::context(hex2bin($h['user_random']), hex2bin($h['dev_random']));
    $y = tpapScalar($h['y']);
    $devShare = P256::add(P256::mul($y, P256::generator()), P256::mul($w0, P256::decode(hex2bin(TpapSpake2p::N))));
    $p = TpapSpake2p::proveWith($w0, $w1, tpapScalar($h['x']), $context, '', '', hex2bin($h['dev_share']));

    expect($credential)->toBe($h['credential'])
        ->and(bin2hex(hash_pbkdf2('sha256', $credential, hex2bin($h['salt']), $h['iterations'], 80, true)))->toBe($h['pbkdf2'])
        ->and(bin2hex(P256::scalarBytes($w0)))->toBe($h['w0'])
        ->and(bin2hex(P256::scalarBytes($w1)))->toBe($h['w1'])
        ->and(bin2hex($context))->toBe($h['context'])
        ->and(bin2hex(P256::encode($devShare)))->toBe($h['dev_share'])
        ->and(bin2hex($p->share))->toBe($h['share'])
        ->and(bin2hex($p->z))->toBe($h['z'])
        ->and(bin2hex($p->v))->toBe($h['v'])
        ->and(bin2hex($p->mainKey))->toBe($h['main_key'])
        ->and(bin2hex($p->proverConfirmKey))->toBe($h['prover_confirm_key'])
        ->and(bin2hex($p->verifierConfirmKey))->toBe($h['verifier_confirm_key'])
        ->and(bin2hex($p->sharedKey))->toBe($h['shared_key'])
        ->and(bin2hex($p->confirm))->toBe($h['user_confirm'])
        ->and($p->verify(hex2bin($h['dev_confirm'])))->toBeTrue();
});

test('the share of a random x still leads to the keys the device derives', function () {
    $h = tpapVectors()['handshake'];
    $p = TpapSpake2p::prove($h['credential'], hex2bin($h['salt']), $h['iterations'], hex2bin($h['user_random']),
        hex2bin($h['dev_random']), hex2bin($h['dev_share']));

    expect(strlen($p->share))->toBe(65)
        ->and(bin2hex($p->share))->not->toBe($h['share'])
        ->and(strlen($p->sharedKey))->toBe(32);
});

test('a dev_share off the curve or at the identity is a response error', function () {
    $h = tpapVectors()['handshake'];
    $prove = fn (string $devShare) => TpapSpake2p::prove($h['credential'], hex2bin($h['salt']), 1, hex2bin($h['user_random']),
        hex2bin($h['dev_random']), $devShare);
    [$w0] = TpapSpake2p::deriveW0W1($h['credential'], hex2bin($h['salt']), 1);
    $maskOnly = P256::encode(P256::mul($w0, P256::decode(hex2bin(TpapSpake2p::N))));

    expect(fn () => $prove("\x04".str_repeat("\x01", 64)))
        ->toThrow(TapoError::class, "Response error: The device's share (`dev_share`) is not a point on the P-256 curve")
        ->and(fn () => $prove($maskOnly))
        ->toThrow(TapoError::class, "Response error: The device's share (`dev_share`) leads to a key that is not secret");
});

// ----- The login bodies (tpap_protocol.rs)

test('pake_register and pake_share bodies are what serde writes', function () {
    $h = tpapVectors()['handshake'];
    $p = TpapSpake2p::proveWith(tpapScalar($h['w0']), tpapScalar($h['w1']), tpapScalar($h['x']), hex2bin($h['context']), '', '', hex2bin($h['dev_share']));

    expect(TpapTransport::registerRequest('userpw', hex2bin($h['user_random'])))->toBe($h['register_request'])
        ->and(TpapTransport::shareRequest($p))->toBe($h['share_request'])
        ->and(TpapTransport::requestPath($h['stok']))->toBe($h['request_path']);
});

test('the pake_register result is checked as the crate checks it', function () {
    $result = json_decode(tpapVectors()['handshake']['register_response'], true)['result'];
    $r = TpapTransport::registration($result);
    $bad = fn (array $change) => fn () => TpapTransport::registration(array_merge($result, $change));

    expect($r['iterations'])->toBe(10000)
        ->and(bin2hex($r['devRandom']))->toBe(tpapVectors()['handshake']['dev_random'])
        ->and(bin2hex($r['salt']))->toBe(tpapVectors()['handshake']['salt'])
        ->and($r['extraCrypt'])->toBe(['params' => ['passwd_id' => 2], 'type' => 'password_shadow'])
        ->and($bad(['cipher_suites' => 2]))->toThrow(TapoError::class, 'Response error: The device picked cipher suite 2, which is not supported')
        ->and($bad(['encryption' => 'aes_256_gcm']))->toThrow(TapoError::class, 'Response error: The device picked the `aes_256_gcm` encryption, which is not supported')
        ->and($bad(['iterations' => 0]))->toThrow(TapoError::class, 'Response error: The device asks for 0 PBKDF2 iterations, which is outside of 1 to 100000')
        ->and($bad(['iterations' => 100001]))->toThrow(TapoError::class, 'The device asks for 100001 PBKDF2 iterations')
        ->and($bad(['dev_random' => base64_encode('short')]))->toThrow(TapoError::class, "Response error: The device's `dev_random` of 5 bytes is not 32 bytes long")
        ->and($bad(['dev_salt' => '***']))->toThrow(TapoError::class, "Response error: The device's `dev_salt` is not valid base64");
});

// ----- The session cipher (tpap_cipher.rs)

test('the cipher key and base nonce come from the shared key', function () {
    $h = tpapVectors()['handshake'];
    $c = tpapVectors()['ccm'];

    expect(bin2hex((new TpapCipher(hex2bin($h['shared_key']), $h['start_seq']))->key))->toBe($h['key'])
        ->and(bin2hex((new TpapCipher(hex2bin($h['shared_key']), $h['start_seq']))->baseNonce))->toBe($h['base_nonce'])
        ->and(bin2hex((new TpapCipher(hex2bin($c['shared_key']), 0))->key))->toBe($c['key'])
        ->and(bin2hex((new TpapCipher(hex2bin($c['shared_key']), 0))->baseNonce))->toBe($c['base_nonce']);
});

test('requests encrypt to the crate bytes from start_seq on, and responses decrypt', function () {
    $h = tpapVectors()['handshake'];
    $c = new TpapCipher(hex2bin($h['shared_key']), $h['start_seq']);
    foreach ($h['exchanges'] as $x) {
        [$body, $seq] = $c->encrypt($x['request_plain']);
        expect($seq)->toBe($x['seq'])
            ->and(bin2hex($body))->toBe($x['request_body'])
            ->and($c->decrypt($x['seq'], hex2bin($x['response_body'])))->toBe($x['response_plain']);
    }
});

test('the cipher matches the crate known answer and wraps seq as an i32', function () {
    $v = tpapVectors()['ccm'];
    $c = new TpapCipher(hex2bin($v['shared_key']), $v['wrap']['from']);
    $energy = '{"method":"get_emeter_data","params":null}';

    expect(bin2hex($c->encryptAt($v['known_answer']['seq'], $v['known_answer']['plain'])))->toBe($v['known_answer']['body'])
        ->and(bin2hex($c->nonce($v['wrap']['from'])))->toBe($v['wrap']['nonce_max'])
        ->and(bin2hex($c->nonce($v['wrap']['next'])))->toBe($v['wrap']['nonce_min'])
        ->and(bin2hex($c->nonce(-1)))->toBe($v['wrap']['nonce_minus_one'])
        ->and(bin2hex($c->encrypt($energy)[0]))->toBe($v['wrap']['body_max'])
        ->and($c->encrypt($energy))->toBe([hex2bin($v['wrap']['body_min']), $v['wrap']['next']]);
});

test('a short, out-of-sequence or forged response fails to decrypt with the crate texts', function () {
    $x = tpapVectors()['handshake']['exchanges'][0];
    $c = new TpapCipher(hex2bin(tpapVectors()['handshake']['shared_key']), 0);
    $other = new TpapCipher(str_repeat("\1", 32), 0);

    expect(fn () => $c->decrypt(1, str_repeat("\0", 19)))
        ->toThrow(TapoError::class, 'Response of 19 bytes is shorter than its 4-byte sequence number and 16-byte tag')
        ->and(fn () => $c->decrypt(1235, hex2bin($x['response_body'])))
        ->toThrow(TapoError::class, 'Response has the sequence number 1234, but the request has 1235')
        ->and(fn () => $other->decrypt($x['seq'], hex2bin($x['response_body'])))
        ->toThrow(TapoError::class, 'Decryption error: Error');
});

// ----- TpapInfo and the discover (tpap_protocol.rs)

test('the TPAP discover request and answers are read as the crate reads them', function () {
    $t = klapVectors()['tpap_discover'];

    expect(TpapInfo::discoverJson())->toBe($t['request'])
        ->and(TpapInfo::parseDiscoverResponse($t['klap_answer']))->toBeNull()
        ->and(TpapInfo::parseDiscoverResponse($t['tpap_answer']))->toBeInstanceOf(TpapInfo::class)
        ->and(TpapInfo::parseDiscoverResponse(null))->toBeNull()
        ->and(TpapInfo::parseDiscoverResponse(['error_code' => -1008]))->toBeNull()
        ->and(TpapInfo::parseDiscoverResponse(['error_code' => 0, 'result' => ['tpap' => 'x']]))->toBeNull()
        ->and(fn () => TpapInfo::parseDiscoverResponse(['error_code' => 0, 'result' => ['tpap' => ['tls' => 0]]]))
        ->toThrow(TapoError::class, 'Unsupported protocol: TPAP: The device uses a variant of the TPAP protocol that is not supported yet (tpap: {"tls":0}).');

    try {
        TpapInfo::parseDiscoverResponse(['error_code' => -2101]);
        $this->fail('expected the locked-device error');
    } catch (TapoError $e) {
        expect($e->kind)->toBe(TapoErrorKind::Unauthorized)->and($e->subKind)->toBe('TPAP_AUTH_ATTEMPTS_LIMIT');
    }
});

test('the TPAP URL takes the announced port unless the address names one', function () {
    $info = TpapInfo::fromAnnouncement(['tls' => 0, 'port' => 4433, 'pake' => [2]]);
    $tls = TpapInfo::fromAnnouncement(['tls' => 1, 'port' => 443, 'pake' => [2]]);

    expect($info->url('192.168.1.50'))->toBe('http://192.168.1.50:4433')
        ->and($info->url('127.0.0.1:8080'))->toBe('http://127.0.0.1:8080')
        ->and($info->url('[fe80::1]'))->toBe('http://[fe80::1]:4433')
        ->and($tls->url('192.168.1.50'))->toBe('https://192.168.1.50:443')
        ->and($info->passcodeType())->toBe('userpw')
        ->and(fn () => TpapInfo::fromAnnouncement(['tls' => 2, 'port' => 80])->url('h'))->toThrow(TapoError::class, '(tls: 2)')
        ->and(fn () => TpapInfo::fromAnnouncement(['port' => 80, 'pake' => [0, 2]])->passcodeType())->toThrow(TapoError::class, '(pake: [0, 2])')
        ->and(fn () => TpapInfo::fromAnnouncement(['port' => 80])->passcodeType())->toThrow(TapoError::class, '(pake: [])')
        ->and(fn () => TpapInfo::fromAnnouncement(['port' => 70000]))->toThrow(TapoError::class, '(tpap: {"port":70000})');
});

// ----- Against a fake TPAP plug on 127.0.0.1, compared with what the Rust driver returned.

dataset('crate checks', fn () => collect(tpapVectors()['crate_check'])->mapWithKeys(fn ($c) => [$c['scenario'] => [$c]])->all());

test('info and read over TPAP match the Rust driver for each password transform', function (array $want) {
    $plug = new FakeTpapPlug($want['scenario']);
    try {
        $driver = new TapoP110Driver(new DriverConfig($plug->address, tpapCredentials(), 3000));
        $info = $driver->info();
        $reading = $driver->read();
    } finally {
        $plug->stop();
    }

    expect($plug->extraCrypt())->toBe($want['extra_crypt'])
        ->and([$info->mac, $info->model, $info->relayOn, $info->onTimeS])
        ->toBe([$want['info']['mac'], $want['info']['model'], $want['info']['relay_on'], $want['info']['on_time_s']])
        ->and([$reading->powerW, $reading->voltageV, $reading->currentA])
        ->toBe([$want['reading']['power_w'], $want['reading']['voltage_v'], $want['reading']['current_a']])
        ->and($plug->paths)->toBe($want['paths'])
        ->and($plug->subMethods)->toBe($want['sub_methods'])
        ->and($plug->loginBodies)->toBe($want['login_bodies'])
        ->and($plug->contentTypes)->toBe($want['content_types'])
        ->and($plug->requestPlains)->toBe($want['request_plains'])
        ->and($plug->requestSeqs)->toBe($want['request_seqs']);
})->with('crate checks');

dataset('rust tpap error scenarios', fn () => collect(tpapVectors()['errors'])->mapWithKeys(fn ($s) => [$s['scenario'] => [$s]])->all());

test('each failure of the fake TPAP plug gives the error the Rust driver gave', function (array $s) {
    $plug = new FakeTpapPlug($s['scenario']);
    try {
        $driver = new TapoP110Driver(new DriverConfig(
            $plug->address,
            tpapCredentials($s['driver_password_matches'] ? Constants::TAPO_PASSWORD : 'another-password'),
            500,
        ));
        $call = $s['call'];
        $driver->$call();
        $this->fail('expected a DriverError');
    } catch (DriverError $e) {
        $want = json_decode(str_replace('{address}', $plug->address, json_encode($s['error'])), true);
        expect(['detail' => $e->detail, 'kind' => $e->kind->value, 'message' => $e->getMessage()])->toBe($want)
            ->and($plug->paths)->toBe($s['paths'])
            ->and($plug->subMethods)->toBe($s['sub_methods']);
    } finally {
        $plug->stop();
    }
})->with('rust tpap error scenarios');

// ----- Which protocol (tapo_protocol.rs login)

test('a plug of unknown protocol that answers the discover with TPAP is logged in to over TPAP', function () {
    $plug = new FakeTpapPlug;
    try {
        $p = new TapoProtocol($plug->address, tpapCredentials(), 3.0);
        $p->connect(new NullCancellation);
        $info = $p->request(TapoProtocol::GET_DEVICE_INFO, new NullCancellation);
    } finally {
        $plug->stop();
    }

    expect($p->protocol())->toBe(DiscoveryPacket::TPAP)
        ->and($info['model'])->toBe('P110M')
        ->and($plug->subMethods)->toBe(['discover', 'pake_register', 'pake_share']);
});

test('a plug of unknown protocol that answers the discover without TPAP is logged in to over KLAP', function () {
    $plug = new FakeKlapPlug;
    try {
        $p = new TapoProtocol($plug->address, tpapCredentials(), 3.0);
        $p->connect(new NullCancellation);
    } finally {
        $plug->stop();
    }

    expect($p->protocol())->toBe(DiscoveryPacket::KLAP)
        ->and($plug->paths)->toBe(['/', '/app/handshake1', '/app/handshake2']);
});

test('a KLAP hint skips the discover, and a TPAP announcement logs in over TPAP at its port', function () {
    $klap = new FakeKlapPlug;
    $tpap = new FakeTpapPlug;
    try {
        $k = new TapoProtocol($klap->address, tpapCredentials(), 3.0, hint: DiscoveryPacket::KLAP);
        $k->connect(new NullCancellation);
        $t = new TapoProtocol('127.0.0.1', tpapCredentials(), 3.0, 80, TpapInfo::fromAnnouncement(['tls' => 0, 'port' => $tpap->port(), 'pake' => [2]]));
        $t->connect(new NullCancellation);
    } finally {
        $klap->stop();
        $tpap->stop();
    }

    expect($k->protocol())->toBe(DiscoveryPacket::KLAP)
        ->and($klap->paths)->toBe(['/app/handshake1', '/app/handshake2'])
        ->and($t->protocol())->toBe(DiscoveryPacket::TPAP)
        ->and($tpap->subMethods)->toBe(['pake_register', 'pake_share']);
});

test('the discover takes the announced web server port, which the TPAP login does not', function () {
    $klap = new FakeKlapPlug;
    try {
        $p = new TapoProtocol('127.0.0.1', tpapCredentials(), 3.0, $klap->port());
        $p->connect(new NullCancellation);
    } finally {
        $klap->stop();
    }

    expect($p->protocol())->toBe(DiscoveryPacket::KLAP)
        ->and($klap->paths)->toBe(['/', '/app/handshake1', '/app/handshake2']);
});

test('a locked plug and a failed TPAP login never fall back to KLAP', function (string $scenario, string $password, DriverErrorKind $kind) {
    $plug = new FakeTpapPlug($scenario);
    try {
        (new TapoP110Driver(new DriverConfig($plug->address, tpapCredentials($password), 1000)))->info();
        $this->fail('expected a DriverError');
    } catch (DriverError $e) {
        expect($e->kind)->toBe($kind)
            ->and(array_filter($plug->paths, fn ($p) => str_starts_with($p, '/app')))->toBe([]);
    } finally {
        $plug->stop();
    }
})->with([
    'discover -2101' => ['discover_code_-2101', Constants::TAPO_PASSWORD, DriverErrorKind::Auth],
    'wrong password' => ['ok', 'another-password', DriverErrorKind::Auth],
    'pake_register 500' => ['register_500', Constants::TAPO_PASSWORD, DriverErrorKind::Protocol],
]);
