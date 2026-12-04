<?php

declare(strict_types=1);

namespace Tests\Unit\Tapo;

use Amp\DeferredFuture;
use Amp\Http\Server\DefaultErrorHandler;
use Amp\Http\Server\Request;
use Amp\Http\Server\RequestHandler\ClosureRequestHandler;
use Amp\Http\Server\Response;
use Amp\Http\Server\SocketHttpServer;
use App\Drivers\Tapo\KlapCipher;
use Psr\Log\NullLogger;
use Tests\Support\Constants;

/**
 * A KLAP plug on 127.0.0.1 for tests: the PHP twin of the fake plug in
 * crates/wattlark-drivers/examples/klap_vectors, with the same scenario names as the vectors'
 * "errors" list ("ok" answers everything).
 */
final class FakeKlapPlug
{
    public const string SET_COOKIE = 'TP_SESSIONID=0123456789ABCDEF0123456789ABCDEF;TIMEOUT=86400';

    /** @var list<string> request paths, with ?seq=N written as ?seq={seq} */
    public array $paths = [];

    public ?string $handshake2Cookie = null;

    /** @var list<string> */
    public array $requestPlains = [];

    public readonly string $address;

    private ?string $localSeed = null;

    private readonly string $remoteSeed;

    private readonly SocketHttpServer $server;

    private readonly DeferredFuture $stopped;

    public function __construct(
        public readonly string $scenario = 'ok',
        private readonly string $password = Constants::TAPO_PASSWORD,
        /** @var array<string, mixed>|null get_device_info result; null uses the vectors' */
        private readonly ?array $deviceInfo = null,
    ) {
        $this->remoteSeed = hex2bin('a0a1a2a3a4a5a6a7a8a9aaabacadaeaf');
        $this->stopped = new DeferredFuture;
        $this->server = SocketHttpServer::createForDirectAccess(new NullLogger, enableCompression: false);
        $this->server->expose('127.0.0.1:0');
        $this->server->start(new ClosureRequestHandler($this->handle(...)), new DefaultErrorHandler);
        $this->address = (string) $this->server->getServers()[0]->getAddress();
    }

    public function port(): int
    {
        return (int) substr($this->address, strrpos($this->address, ':') + 1);
    }

    public function stop(): void
    {
        if (! $this->stopped->isComplete()) {
            $this->stopped->complete();
        }
        $this->server->stop();
    }

    private function handle(Request $request): Response
    {
        $path = $request->getUri()->getPath();
        $query = $request->getUri()->getQuery();
        $this->paths[] = $path.($query === '' ? '' : '?'.preg_replace('/^seq=-?\d+$/', 'seq={seq}', $query));
        $body = $request->getBody()->buffer();

        if ($this->scenario === 'silent') {
            $this->stopped->getFuture()->await();

            return new Response(500);
        }

        $auth = KlapCipher::authHash(Constants::TAPO_LOGIN, $this->password);

        if ($path === '/') {
            $answer = $this->scenario === 'tpap'
                ? ['error_code' => 0, 'result' => ['sub_method' => 'discover', 'tpap_preferred' => true, 'mac' => 'AABBCCDDEE01',
                    'tpap' => ['tls' => 0, 'dac' => 1, 'noc' => 1, 'pake' => [2], 'port' => 80]]]
                : ['error_code' => 0, 'result' => ['sub_method' => 'discover', 'tpap_preferred' => false]];

            return new Response(200, ['content-type' => 'application/json'], json_encode($answer));
        }

        if ($path === '/app/handshake1') {
            if ($this->scenario === 'handshake1_403') {
                return new Response(403);
            }
            if ($this->scenario === 'handshake1_500') {
                return new Response(500);
            }
            $this->localSeed = $body;
            $headers = $this->scenario === 'no_session_cookie' ? [] : ['set-cookie' => self::SET_COOKIE];

            return new Response(200, $headers, $this->remoteSeed.KlapCipher::handshake1Hash($body, $this->remoteSeed, $auth));
        }

        if ($path === '/app/handshake2') {
            $this->handshake2Cookie = $request->getHeader('cookie');
            if ($this->scenario === 'handshake2_403') {
                return new Response(403);
            }
            if ($body !== KlapCipher::handshake2Payload((string) $this->localSeed, $this->remoteSeed, $auth)) {
                return new Response(400);
            }

            return new Response(200);
        }

        if ($path === '/app/request' && preg_match('/^seq=(-?\d+)$/', $query, $m) === 1) {
            if ($this->scenario === 'request_403') {
                return new Response(403);
            }
            if ($this->scenario === 'request_500') {
                return new Response(500);
            }
            $seq = (int) $m[1];
            $cipher = new KlapCipher((string) $this->localSeed, $this->remoteSeed, $auth);
            $sig = hash('sha256', $cipher->sig.pack('N', $seq & 0xFFFFFFFF).substr($body, 32), true);
            if (substr($body, 0, 32) !== $sig) {
                return new Response(400);
            }
            $plain = $cipher->decrypt($seq, $body);
            $this->requestPlains[] = $plain;
            $method = json_decode($plain, true)['method'] ?? '';

            $answer = match (true) {
                str_starts_with($this->scenario, 'device_code_') => ['error_code' => (int) substr($this->scenario, 12)],
                $this->scenario === 'empty_result' => ['error_code' => 0],
                $method === 'get_device_info' => ['error_code' => 0, 'result' => $this->info()],
                $method === 'get_emeter_data' => ['error_code' => 0, 'result' => [
                    'current_ma' => 1099, 'voltage_mv' => 240695, 'power_mw' => 234838, 'energy_wh' => 8725, 'energy_mwh' => 8725929,
                ]],
                default => ['error_code' => -1002],
            };

            return new Response(200, [], $cipher->encryptAt($seq, json_encode($answer)));
        }

        return new Response(404);
    }

    /** @return array<string, mixed> */
    private function info(): array
    {
        $info = $this->deviceInfo ?? json_decode(
            json_decode(file_get_contents(__DIR__.'/../../Fixtures/klap_vectors.json'), true)['klap']['exchanges'][0]['response_plain'],
            true,
        )['result'];
        if ($this->scenario === 'bad_mac') {
            $info['mac'] = 'not-a-mac';
        }

        return $info;
    }
}
