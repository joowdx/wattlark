<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use RuntimeException;

/**
 * The UDP 20002 discovery datagram of tapo 0.13.0 (aes_discovery_query_generator.rs) and the
 * reading of replies (device_discovery_raw.rs, discovery_raw_result.rs).
 */
final class DiscoveryPacket
{
    public const string KLAP = 'klap';

    public const string TPAP = 'tpap';

    /** HTTPS without a TPAP announcement: cameras, never a plug. */
    public const string AES_SSL = 'aes_ssl';

    /** The old AES protocol, which the crate does not support. */
    public const string AES = 'aes';

    /** Nothing announced: the crate asks the device (TPAP discover, then KLAP). */
    public const string UNKNOWN = 'unknown';

    private const int HEADER = 16;

    /** A probe with a fresh random serial and a fresh 1024-bit RSA key, as the crate makes one. */
    public static function newProbe(): string
    {
        $key = openssl_pkey_new(['private_key_bits' => 1024, 'private_key_type' => OPENSSL_KEYTYPE_RSA])
            ?: throw new RuntimeException('cannot generate the discovery RSA key');
        $rsa = openssl_pkey_get_details($key)['rsa'];

        return self::probe(random_bytes(4), self::pkcs1PemFromModulus($rsa['n'], $rsa['e']));
    }

    /** op code 1: {"params":{"rsa_key": PEM}}. */
    public static function probe(string $serial, string $publicPem): string
    {
        $payload = json_encode(['params' => ['rsa_key' => $publicPem]], JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES);

        return self::packet($serial, 1, $payload);
    }

    /**
     * version 2, type 0, op code, payload size, flags 17, padding 0, 4-byte serial, CRC32 (IEEE)
     * of the whole packet computed with 0x5A6B7C8D in its place, then the payload.
     */
    public static function packet(string $serial, int $opCode, string $payload): string
    {
        $packet = pack('CCnnCC', 2, 0, $opCode, strlen($payload) & 0xFFFF, 17, 0).$serial."\x5A\x6B\x7C\x8D".$payload;

        return substr_replace($packet, pack('N', self::crc32($packet)), 12, 4);
    }

    /** CRC32 of a packet, with the placeholder in the CRC field as it was when the CRC was taken. */
    public static function crc32(string $packet): int
    {
        return crc32(substr($packet, 0, 12)."\x5A\x6B\x7C\x8D".substr($packet, 16));
    }

    /** PKCS#1 RSAPublicKey PEM, 64-column LF lines and a trailing LF (rsa's to_pkcs1_pem(LF)). */
    public static function pkcs1PemFromModulus(string $n, string $e): string
    {
        $der = self::der(0x30, self::derInteger($n).self::derInteger($e));

        return "-----BEGIN RSA PUBLIC KEY-----\n"
            .chunk_split(base64_encode($der), 64, "\n")
            ."-----END RSA PUBLIC KEY-----\n";
    }

    /** The JSON after the 16-byte header, or null (no payload, or not JSON). */
    public static function parseReply(string $datagram): mixed
    {
        if (strlen($datagram) <= self::HEADER) {
            return null;
        }
        $text = mb_scrub(substr($datagram, self::HEADER), 'UTF-8');

        return json_decode($text, true);
    }

    /** DiscoveryRawResult::auth_protocol(). */
    public static function authProtocol(mixed $message): string
    {
        $result = is_array($message) ? ($message['result'] ?? null) : null;
        $scheme = is_array($result) ? ($result['mgt_encrypt_schm'] ?? null) : null;
        $tpap = is_array($result) ? ($result['tpap'] ?? null) : null;
        $tpap = is_array($tpap) && ($tpap === [] || ! array_is_list($tpap));

        if (is_array($scheme) && ($scheme['is_support_https'] ?? null) === true) {
            return $tpap ? self::TPAP : self::AES_SSL;
        }

        return match (is_array($scheme) ? ($scheme['encrypt_type'] ?? null) : null) {
            'KLAP' => self::KLAP,
            'AES' => self::AES,
            'TPAP' => $tpap ? self::TPAP : self::UNKNOWN,
            default => self::UNKNOWN,
        };
    }

    /** The announced web server port, when it is a u16. */
    public static function httpPort(mixed $message): ?int
    {
        $port = is_array($message) ? ($message['result']['mgt_encrypt_schm']['http_port'] ?? null) : null;

        return is_int($port) && $port >= 0 && $port <= 0xFFFF ? $port : null;
    }

    private static function derInteger(string $bytes): string
    {
        $bytes = ltrim($bytes, "\0");
        if ($bytes === '' || ord($bytes[0]) & 0x80) {
            $bytes = "\0".$bytes;
        }

        return self::der(0x02, $bytes);
    }

    private static function der(int $tag, string $content): string
    {
        $len = strlen($content);
        if ($len < 0x80) {
            return chr($tag).chr($len).$content;
        }
        $lenBytes = ltrim(pack('N', $len), "\0");

        return chr($tag).chr(0x80 | strlen($lenBytes)).$lenBytes.$content;
    }
}
