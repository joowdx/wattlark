<?php

use Amp\Future;
use Amp\Socket\InternetAddress;
use App\Drivers\Credentials;
use App\Drivers\DiscoveredPlug;
use App\Drivers\DriverError;
use App\Drivers\DriverErrorKind;
use App\Drivers\Tapo\DiscoveryPacket;
use App\Drivers\Tapo\TapoDiscoverer;
use Tests\Support\Constants;
use Tests\Unit\Tapo\FakeKlapPlug;
use Tests\Unit\Tapo\FakeTpapPlug;

use function Amp\async;
use function Amp\Socket\bindUdpSocket;

require_once __DIR__.'/helpers.php';

function discoveryVectors(): array
{
    return klapVectors()['discovery'];
}

/** DER length + SEQUENCE{INTEGER n, INTEGER e} reader, enough to check a PKCS#1 public key. */
function pkcs1Integers(string $pem): array
{
    $der = base64_decode(preg_replace('/-----[^-]+-----|\s/', '', $pem), true);
    $pos = 0;
    $read = function () use ($der, &$pos): array {
        $tag = ord($der[$pos++]);
        $len = ord($der[$pos++]);
        if ($len & 0x80) {
            $n = $len & 0x7F;
            $len = 0;
            for ($i = 0; $i < $n; $i++) {
                $len = ($len << 8) | ord($der[$pos++]);
            }
        }

        return [$tag, $len];
    };
    [$tag] = $read();
    expect($tag)->toBe(0x30);
    $ints = [];
    for ($i = 0; $i < 2; $i++) {
        [$tag, $len] = $read();
        expect($tag)->toBe(0x02);
        $ints[] = bin2hex(ltrim(substr($der, $pos, $len), "\0"));
        $pos += $len;
    }
    expect($pos)->toBe(strlen($der));

    return $ints;
}

test('the probe is the crate probe for a fixed serial and key', function () {
    $d = discoveryVectors();

    expect(bin2hex(DiscoveryPacket::probe(hex2bin($d['serial']), $d['rsa_public_pem'])))->toBe($d['probe']);
});

test('the probe header carries version, op code, size, flags, serial and a CRC32 over the packet', function () {
    $d = discoveryVectors();
    $p = hex2bin($d['probe']);
    $h = unpack('Cversion/Ctype/nop/nsize/Cflags/Cpad/Nserial/Ncrc', $p);

    expect($h['version'])->toBe(2)
        ->and($h['type'])->toBe(0)
        ->and($h['op'])->toBe(1)
        ->and($h['size'])->toBe(strlen($p) - 16)
        ->and($h['flags'])->toBe(17)
        ->and($h['pad'])->toBe(0)
        ->and(sprintf('%08x', $h['serial']))->toBe($d['serial'])
        ->and(substr($p, 16))->toBe($d['probe_json'])
        ->and($h['crc'])->toBe(crc32(substr($p, 0, 12)."\x5A\x6B\x7C\x8D".substr($p, 16)))
        ->and(DiscoveryPacket::crc32($p))->toBe(crc32(substr($p, 0, 12)."\x5A\x6B\x7C\x8D".substr($p, 16)));
});

test('the replies in the vectors carry a valid CRC32 as well', function () {
    foreach (['klap_reply', 'tpap_reply'] as $k) {
        $p = hex2bin(discoveryVectors()[$k]);
        expect(unpack('N', substr($p, 12, 4))[1])->toBe(DiscoveryPacket::crc32($p))
            ->and(bin2hex(DiscoveryPacket::packet(substr($p, 8, 4), 2, substr($p, 16))))->toBe(discoveryVectors()[$k]);
    }
});

test('the PKCS#1 PEM is built from the modulus and exponent as the crate writes it', function () {
    $pem = discoveryVectors()['rsa_public_pem'];
    [$n, $e] = pkcs1Integers($pem);

    expect(DiscoveryPacket::pkcs1PemFromModulus(hex2bin($n), hex2bin($e)))->toBe($pem);
});

test('a fresh probe has a 1024-bit PKCS#1 key, LF lines and a valid CRC', function () {
    $probe = DiscoveryPacket::newProbe();
    $json = json_decode(substr($probe, 16), true);
    $pem = $json['params']['rsa_key'];
    [$n, $e] = pkcs1Integers($pem);

    expect($pem)->toStartWith("-----BEGIN RSA PUBLIC KEY-----\n")
        ->and($pem)->toEndWith("-----END RSA PUBLIC KEY-----\n")
        ->and($pem)->not->toContain("\r")
        ->and(strlen(hex2bin($n)) * 8)->toBe(1024)
        ->and($e)->toBe('010001')
        ->and(unpack('N', substr($probe, 12, 4))[1])->toBe(DiscoveryPacket::crc32($probe));
});

test('replies are read as the crate reads them', function () {
    $d = discoveryVectors();
    $klap = DiscoveryPacket::parseReply(hex2bin($d['klap_reply']));
    $tpap = DiscoveryPacket::parseReply(hex2bin($d['tpap_reply']));

    expect($klap)->toBe($d['klap_reply_json'])
        ->and(DiscoveryPacket::parseReply(str_repeat("\0", 16)))->toBeNull()
        ->and(DiscoveryPacket::parseReply(str_repeat("\0", 16).'{not json'))->toBeNull()
        ->and(DiscoveryPacket::authProtocol($klap))->toBe(DiscoveryPacket::KLAP)
        ->and(DiscoveryPacket::authProtocol($tpap))->toBe(DiscoveryPacket::TPAP)
        ->and(DiscoveryPacket::authProtocol(null))->toBe(DiscoveryPacket::UNKNOWN)
        ->and(DiscoveryPacket::authProtocol(['result' => ['mgt_encrypt_schm' => ['encrypt_type' => 'TPAP']]]))->toBe(DiscoveryPacket::UNKNOWN)
        ->and(DiscoveryPacket::authProtocol(['result' => ['mgt_encrypt_schm' => ['encrypt_type' => 'AES']]]))->toBe(DiscoveryPacket::AES)
        ->and(DiscoveryPacket::authProtocol(['result' => ['mgt_encrypt_schm' => ['is_support_https' => true]]]))->toBe(DiscoveryPacket::AES_SSL)
        ->and(DiscoveryPacket::httpPort($klap))->toBe(80)
        ->and(DiscoveryPacket::httpPort(['result' => ['mgt_encrypt_schm' => ['http_port' => 70000]]]))->toBeNull()
        ->and(DiscoveryPacket::httpPort(null))->toBeNull();
});

// ----- Loopback: a UDP "plug" on 127.0.0.1 answers the probe, as the Rust cross-check did.

/**
 * Answers the first probe it gets with $reply (op code 2) and returns the probe it saw.
 *
 * @return array{0: int, 1: Future<string>}
 */
function udpPlug(array $reply): array
{
    $socket = bindUdpSocket('udp://127.0.0.1:0');
    $port = $socket->getAddress()->getPort();
    $future = async(function () use ($socket, $reply): string {
        [$from, $probe] = $socket->receive();
        $socket->send($from, DiscoveryPacket::packet(substr($probe, 8, 4), 2, json_encode($reply, JSON_UNESCAPED_SLASHES)));
        $socket->close();

        return $probe;
    });

    return [$port, $future];
}

function tapoCredentials(): Credentials
{
    return new Credentials(Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
}

test('a KLAP plug is found from its device info, as the Rust discoverer found it', function () {
    $plug = new FakeKlapPlug;
    $reply = discoveryVectors()['klap_reply_json'];
    $reply['result']['mgt_encrypt_schm']['http_port'] = $plug->port();
    [$port, $probe] = udpPlug($reply);
    try {
        $found = (new TapoDiscoverer($port))->discover('127.0.0.1', tapoCredentials(), 5000);
    } finally {
        $plug->stop();
    }

    expect(array_map(fn (DiscoveredPlug $f) => ['ip' => $f->ip, 'mac' => $f->mac, 'model' => $f->model], $found))
        ->toBe(discoveryVectors()['crate_found'])
        ->and(substr($probe->await(), 0, 4))->toBe("\x02\x00\x00\x01")
        ->and($plug->paths)->toBe(['/app/handshake1', '/app/handshake2', '/app/request?seq={seq}']);
});

test('a KLAP plug that refuses the credentials makes the scan an Auth error', function () {
    $plug = new FakeKlapPlug('ok', 'another-password');
    $reply = discoveryVectors()['klap_reply_json'];
    $reply['result']['mgt_encrypt_schm']['http_port'] = $plug->port();
    [$port] = udpPlug($reply);
    try {
        (new TapoDiscoverer($port))->discover('127.0.0.1', tapoCredentials(), 5000);
        $this->fail('expected a DriverError');
    } catch (DriverError $e) {
        expect($e->kind)->toBe(DriverErrorKind::Auth);
    } finally {
        $plug->stop();
    }
});

test('a plug that announces TPAP is logged in to over TPAP at its TPAP port, as the Rust discoverer did', function () {
    $plug = new FakeTpapPlug;
    $reply = tpapVectors()['discovery']['reply_json'];
    $reply['result']['tpap']['port'] = $plug->port();
    [$port] = udpPlug($reply);
    try {
        $found = (new TapoDiscoverer($port))->discover('127.0.0.1', tapoCredentials(), 5000);
    } finally {
        $plug->stop();
    }

    expect(array_map(fn (DiscoveredPlug $f) => ['ip' => $f->ip, 'mac' => $f->mac, 'model' => $f->model], $found))
        ->toBe(tpapVectors()['discovery']['crate_found'])
        ->and($plug->paths)->toBe(tpapVectors()['discovery']['paths'])
        ->and($plug->subMethods)->toBe(tpapVectors()['discovery']['sub_methods']);
});

test('a TPAP plug that refuses the credentials makes the scan an Auth error', function () {
    $plug = new FakeTpapPlug('ok', 'another-password');
    $reply = tpapVectors()['discovery']['reply_json'];
    $reply['result']['tpap']['port'] = $plug->port();
    [$port] = udpPlug($reply);
    try {
        (new TapoDiscoverer($port))->discover('127.0.0.1', tapoCredentials(), 5000);
        $this->fail('expected a DriverError');
    } catch (DriverError $e) {
        expect($e->kind)->toBe(DriverErrorKind::Auth);
    } finally {
        $plug->stop();
    }
});

test('a plug of another model is not returned', function () {
    $info = json_decode(tpapVectors()['handshake']['exchanges'][0]['response_plain'], true)['result'];
    $info['model'] = 'P100';
    $plug = new FakeTpapPlug(deviceInfo: $info);
    $reply = tpapVectors()['discovery']['reply_json'];
    $reply['result']['tpap']['port'] = $plug->port();
    [$port] = udpPlug($reply);
    try {
        $found = (new TapoDiscoverer($port))->discover('127.0.0.1', tapoCredentials(), 5000);
    } finally {
        $plug->stop();
    }

    expect($found)->toBe([])->and($plug->subMethods)->toBe(['pake_register', 'pake_share']);
});

test('a TPAP announcement that cannot be read is not returned', function () {
    $reply = tpapVectors()['discovery']['reply_json'];
    unset($reply['result']['tpap']['port']);
    [$port] = udpPlug($reply);

    expect((new TapoDiscoverer($port))->discover('127.0.0.1', tapoCredentials(), 5000))->toBe([]);
});

test('a target that is not an IP address is a protocol error', function () {
    expect(fn () => (new TapoDiscoverer)->discover('plug.local', tapoCredentials(), 1000))
        ->toThrow(fn (DriverError $e) => expect([$e->kind, $e->detail])->toBe([DriverErrorKind::Protocol, 'invalid IP address syntax']));
});

test('the scan ends at the timeout when nobody answers', function () {
    $quiet = bindUdpSocket('udp://127.0.0.1:0');
    $start = hrtime(true);
    try {
        $found = (new TapoDiscoverer($quiet->getAddress()->getPort()))->discover('127.0.0.1', tapoCredentials(), 1000);
    } finally {
        $quiet->close();
    }
    $ms = (hrtime(true) - $start) / 1e6;

    expect($found)->toBe([])->and($ms)->toBeGreaterThan(900)->toBeLessThan(2500);
});

test('the scan uses the Tapo discovery port by default', function () {
    expect(TapoDiscoverer::PORT)->toBe(20002)
        ->and((new InternetAddress('127.0.0.1', TapoDiscoverer::PORT))->getPort())->toBe(20002);
});
