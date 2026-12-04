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
use Amp\Socket\ClientTlsContext;
use Amp\Socket\ConnectContext;
use Amp\Socket\ConnectException;
use Amp\Socket\DnsSocketConnector;

/** The crate's reqwest client: one POST at a time, with its timeout and its error mapping. */
final class TapoHttp
{
    private readonly HttpClient $client;

    /** @param  float  $timeoutS  connect and transfer timeout of each request (reqwest's timeout) */
    public function __construct(public readonly float $timeoutS, ?HttpClient $client = null)
    {
        // One connect attempt, as reqwest makes: amphp's default connector retries a refused
        // connection with backoff, which would turn Unreachable into Timeout. TPAP over TLS
        // (tls 1) does not verify the certificate, as in the crate.
        $tls = (new ClientTlsContext(''))->withoutPeerVerification();
        $this->client = $client ?? (new HttpClientBuilder)
            ->usingPool(new UnlimitedConnectionPool(new DefaultConnectionFactory(
                new DnsSocketConnector,
                (new ConnectContext)->withTlsContext($tls),
            )))
            ->followRedirects(0)
            ->retry(0)
            ->build();
    }

    /**
     * POSTs and reads the whole body of a 2xx; HTTP failures become the TapoError reqwest's
     * would map to.
     *
     * @param  array<string, string>  $headers
     * @return array{0: int, 1: string, 2: list<string>} status, body, Set-Cookie headers
     */
    public function post(string $url, string $body, array $headers, Cancellation $cancellation): array
    {
        $request = new Request($url, 'POST', $body);
        $request->setHeaders($headers);
        $request->setTcpConnectTimeout($this->timeoutS);
        $request->setTlsHandshakeTimeout($this->timeoutS);
        $request->setTransferTimeout($this->timeoutS);
        $request->setInactivityTimeout($this->timeoutS);

        try {
            $response = $this->client->request($request, $cancellation);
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
