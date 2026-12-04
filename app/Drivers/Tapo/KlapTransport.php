<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use Amp\Cancellation;
use Amp\CancelledException;
use Amp\Http\Client\Connection\DefaultConnectionFactory;
use Amp\Http\Client\Connection\UnlimitedConnectionPool;
use Amp\Http\Client\HttpClient;
use Amp\Http\Client\HttpClientBuilder;
use Amp\Http\Client\HttpException;
use Amp\Http\Client\Request;
use Amp\Http\Client\SocketException;
use Amp\Http\Client\TimeoutException;
use Amp\Socket\ConnectException;
use Amp\Socket\DnsSocketConnector;
use App\Drivers\Credentials;
use JsonException;

/**
 * KLAP over plain HTTP, as tapo 0.13.0 does it for a device whose protocol is unknown: a TPAP
 * discover first, then the KLAP handshake. A device that answers the discover with TPAP is a
 * TapoError::tpapOnly(); TPAP itself is not ported.
 *
 * Like the crate, a session is never refreshed here: an expired one fails the request with an
 * Unauthorized error, and the caller drops the transport and connects a new one.
 */
final class KlapTransport implements TapoTransport
{
    public const string GET_DEVICE_INFO = 'get_device_info';

    public const string GET_ENERGY_METER_DATA = 'get_emeter_data';

    private const string SESSION_COOKIE = 'TP_SESSIONID';

    private readonly HttpClient $http;

    private ?KlapCipher $cipher = null;

    private ?string $cookie = null;

    /**
     * @param  string  $address  ip or ip:port, as the plug's base URL takes it
     * @param  float  $timeoutS  connect and transfer timeout of each HTTP request (reqwest's timeout)
     * @param  bool  $discoverTpap  false when a discovery reply already announced KLAP
     */
    public function __construct(
        private readonly string $address,
        private readonly Credentials $credentials,
        private readonly float $timeoutS,
        private readonly bool $discoverTpap = true,
        ?HttpClient $http = null,
    ) {
        // One connect attempt, as reqwest makes: amphp's default connector retries a refused
        // connection with backoff, which would turn Unreachable into Timeout.
        $this->http = $http ?? (new HttpClientBuilder)
            ->usingPool(new UnlimitedConnectionPool(new DefaultConnectionFactory(new DnsSocketConnector)))
            ->followRedirects(0)
            ->retry(0)
            ->build();
    }

    public static function requestJson(string $method): string
    {
        return json_encode(['method' => $method, 'params' => null], JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES);
    }

    public static function requestPath(int $seq): string
    {
        return '/app/request?seq='.$seq;
    }

    public static function tpapDiscoverJson(): string
    {
        return json_encode(['method' => 'login', 'params' => ['sub_method' => 'discover']], JSON_THROW_ON_ERROR);
    }

    /**
     * parse_discover_response(): whether the answer to the TPAP discover names TPAP.
     *
     * @throws TapoError when the device says it has locked itself (-2101)
     */
    public static function announcesTpap(mixed $answer): bool
    {
        if (! is_array($answer) || ! is_int($answer['error_code'] ?? null)) {
            return false;
        }
        if ($answer['error_code'] === -2101) {
            throw TapoError::fromErrorCode(-2101);
        }
        if ($answer['error_code'] !== 0) {
            return false;
        }
        $tpap = $answer['result']['tpap'] ?? null;

        return is_array($tpap) && ($tpap === [] || ! array_is_list($tpap));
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
        if ($this->discoverTpap && $this->askTpap($cancellation)) {
            throw TapoError::tpapOnly();
        }
        $this->handshake($cancellation);
    }

    public function request(string $method, Cancellation $cancellation): array
    {
        if ($this->cipher === null || $this->cookie === null) {
            throw TapoError::other('KLAP session not initialized (login first)');
        }
        [$payload, $seq] = $this->cipher->encrypt(self::requestJson($method));
        $url = 'http://'.$this->address.self::requestPath($seq);
        [$status, $body] = $this->post($url, $payload, ['cookie' => $this->cookie], $cancellation);
        if ($status === 401 || $status === 403) {
            throw TapoError::sessionExpired('SESSION_TIMEOUT');
        }
        if ($status < 200 || $status > 299) {
            throw TapoError::httpError($status, 'Request failed');
        }

        try {
            $response = json_decode($this->cipher->decrypt($seq, $body), true, 512, JSON_THROW_ON_ERROR);
        } catch (JsonException $e) {
            throw TapoError::serde($e->getMessage(), $e);
        }
        if (! is_array($response) || array_is_list($response)) {
            throw TapoError::serde('invalid type: expected struct TapoResponse');
        }
        if (! is_int($response['error_code'] ?? null)) {
            throw TapoError::serde('missing field `error_code`');
        }
        if ($response['error_code'] !== 0) {
            throw TapoError::fromErrorCode($response['error_code']);
        }
        $result = $response['result'] ?? null;
        if ($result === null) {
            throw TapoError::emptyResult();
        }
        if (! is_array($result) || ($result !== [] && array_is_list($result))) {
            throw TapoError::serde('invalid type: expected a result object');
        }

        return $result;
    }

    /** TpapProtocol::discover(): only a connect error or a timeout fails it. */
    private function askTpap(Cancellation $cancellation): bool
    {
        try {
            [$status, $body] = $this->post(
                'http://'.$this->address.'/',
                self::tpapDiscoverJson(),
                ['content-type' => 'application/json'],
                $cancellation,
            );
        } catch (TapoError $e) {
            if ($e->kind === TapoErrorKind::HttpConnect || $e->kind === TapoErrorKind::HttpTimeout) {
                throw $e;
            }

            return false;
        }
        if ($status < 200 || $status > 299) {
            return false;
        }
        $answer = json_decode($body, true);

        return $answer !== null && self::announcesTpap($answer);
    }

    private function handshake(Cancellation $cancellation): void
    {
        $base = 'http://'.$this->address.'/app';
        $auth = KlapCipher::authHash($this->credentials->login, $this->credentials->exposePassword());
        $localSeed = random_bytes(16);

        [$status, $body, $setCookies] = $this->post($base.'/handshake1', $localSeed, [], $cancellation);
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

        [$status] = $this->post(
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

    /**
     * POSTs and reads the whole body; HTTP failures become the TapoError reqwest's would map to.
     *
     * @param  array<string, string>  $headers
     * @return array{0: int, 1: string, 2: list<string>} status, body, Set-Cookie headers
     */
    private function post(string $url, string $body, array $headers, Cancellation $cancellation): array
    {
        $request = new Request($url, 'POST', $body);
        $request->setHeaders($headers);
        $request->setTcpConnectTimeout($this->timeoutS);
        $request->setTransferTimeout($this->timeoutS);
        $request->setInactivityTimeout($this->timeoutS);

        try {
            $response = $this->http->request($request, $cancellation);
        } catch (CancelledException|TimeoutException $e) {
            throw TapoError::httpTimeout($url, $e);
        } catch (SocketException $e) {
            throw $e->getPrevious() instanceof ConnectException
                ? TapoError::httpConnect($url, $e)
                : TapoError::httpRequest($url, $e);
        } catch (HttpException $e) {
            throw TapoError::httpRequest($url, $e);
        }

        $status = $response->getStatus();
        try {
            $content = $status >= 200 && $status <= 299 ? $response->getBody()->buffer($cancellation) : '';
        } catch (CancelledException|TimeoutException $e) {
            throw TapoError::httpTimeout($url, $e);
        } catch (\Throwable $e) {
            throw TapoError::httpBody($url, $e);
        }

        return [$status, $content, $response->getHeaderArray('set-cookie')];
    }
}
