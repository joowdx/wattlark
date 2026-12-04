<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use Amp\Cancellation;
use App\Drivers\Credentials;

/**
 * KLAP over plain HTTP, ported from tapo 0.13.0 klap_protocol.rs. TapoProtocol picks it when a
 * device does not take TPAP.
 *
 * Like the crate, a session is never refreshed here: an expired one fails the request with an
 * Unauthorized error, and the caller drops the transport and connects a new one.
 */
final class KlapTransport implements TapoTransport
{
    private const string SESSION_COOKIE = 'TP_SESSIONID';

    private ?KlapCipher $cipher = null;

    private ?string $cookie = null;

    /** @param  string  $address  ip or ip:port, as the plug's base URL takes it */
    public function __construct(
        private readonly string $address,
        private readonly Credentials $credentials,
        private readonly TapoHttp $http,
    ) {}

    public static function requestJson(string $method): string
    {
        return TapoJson::request($method);
    }

    public static function requestPath(int $seq): string
    {
        return '/app/request?seq='.$seq;
    }

    /**
     * "TP_SESSIONID=value" from the Set-Cookie headers.
     *
     * @param  list<string>  $setCookies
     */
    public static function sessionCookie(array $setCookies): string
    {
        foreach ($setCookies as $header) {
            $pair = explode(';', $header, 2)[0];
            $eq = strpos($pair, '=');
            if ($eq !== false && trim(substr($pair, 0, $eq)) === self::SESSION_COOKIE) {
                return self::SESSION_COOKIE.'='.trim(substr($pair, $eq + 1));
            }
        }

        throw TapoError::responseError(self::SESSION_COOKIE.' cookie not found in response');
    }

    public function connect(Cancellation $cancellation): void
    {
        $this->cipher = null;
        $this->cookie = null;
        $this->handshake($cancellation);
    }

    public function request(string $method, Cancellation $cancellation): array
    {
        if ($this->cipher === null || $this->cookie === null) {
            throw TapoError::other('KLAP session not initialized (login first)');
        }
        [$payload, $seq] = $this->cipher->encrypt(self::requestJson($method));
        $url = 'http://'.$this->address.self::requestPath($seq);
        [$status, $body] = $this->http->post($url, $payload, ['cookie' => $this->cookie], $cancellation);
        if ($status === 401 || $status === 403) {
            throw TapoError::sessionExpired('SESSION_TIMEOUT');
        }
        if ($status < 200 || $status > 299) {
            throw TapoError::httpError($status, 'Request failed');
        }

        return TapoJson::result($this->cipher->decrypt($seq, $body));
    }

    private function handshake(Cancellation $cancellation): void
    {
        $base = 'http://'.$this->address.'/app';
        $auth = KlapCipher::authHash($this->credentials->login, $this->credentials->exposePassword());
        $localSeed = random_bytes(16);

        [$status, $body, $setCookies] = $this->http->post($base.'/handshake1', $localSeed, [], $cancellation);
        if ($status < 200 || $status > 299) {
            throw $status === 403 ? TapoError::forbidden() : TapoError::httpError($status, 'Handshake1 failed');
        }
        $cookie = self::sessionCookie($setCookies);
        if (strlen($body) < 16) {
            throw TapoError::responseError(sprintf('Handshake1 response of %d bytes is shorter than its 16-byte seed', strlen($body)));
        }
        $remoteSeed = substr($body, 0, 16);
        if (! hash_equals(KlapCipher::handshake1Hash($localSeed, $remoteSeed, $auth), substr($body, 16))) {
            throw TapoError::hashMismatch();
        }

        [$status] = $this->http->post(
            $base.'/handshake2',
            KlapCipher::handshake2Payload($localSeed, $remoteSeed, $auth),
            ['cookie' => $cookie],
            $cancellation,
        );
        if ($status < 200 || $status > 299) {
            throw TapoError::httpError($status, 'Handshake2 failed');
        }

        $this->cipher = new KlapCipher($localSeed, $remoteSeed, $auth);
        $this->cookie = $cookie;
    }
}
