<?php

declare(strict_types=1);

namespace Tests\Unit\Tapo;

use Amp\DeferredFuture;
use Amp\Http\Server\DefaultErrorHandler;
use Amp\Http\Server\Request;
use Amp\Http\Server\RequestHandler\ClosureRequestHandler;
use Amp\Http\Server\Response;
use Amp\Http\Server\SocketHttpServer;
use App\Drivers\Tapo\P256;
use App\Drivers\Tapo\TpapCipher;
use App\Drivers\Tapo\TpapSpake2p;
use GMP;
use Psr\Log\NullLogger;
use Tests\Support\Constants;

/**
 * A TPAP plug on 127.0.0.1 for tests: the PHP twin of the fake plug of the tpap_vectors generator.
 * It runs the verifier side of SPAKE2+ (RFC 9383 section 3.3) and takes the scenario names of the
 * vectors' "errors" list; "ok" and the crate_check names log in with that extra_crypt.
 */
final class FakeTpapPlug
{
    public const string STOK = '0123456789abcdef0123456789abcdef';

    public const int START_SEQ = 1234;

    public const int ITERATIONS = 10000;

    /** @var list<string> */
    public array $paths = [];

    /** @var list<string> */
    public array $subMethods = [];

    /** @var list<string> login bodies with the random values replaced by placeholders */
    public array $loginBodies = [];

    /** @var list<string> */
    public array $contentTypes = [];

    /** @var list<string> */
    public array $requestPlains = [];

    /** @var list<int> */
    public array $requestSeqs = [];

    public readonly string $address;

    /** @var array{w0: GMP, w1: GMP, y: GMP, context: string, devShare: string}|null */
    private ?array $session = null;

    private ?TpapCipher $cipher = null;

    private readonly SocketHttpServer $server;

    private readonly DeferredFuture $stopped;

    public function __construct(
        public readonly string $scenario = 'ok',
        private readonly string $password = Constants::TAPO_PASSWORD,
        /** @var array<string, mixed>|null get_device_info result; null uses the vectors' */
        private readonly ?array $deviceInfo = null,
    ) {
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

    /** The extra_crypt that pake_register answers with, by scenario. */
    public function extraCrypt(): ?array
    {
        $byScenario = collect(tpapVectors()['crate_check'])->pluck('extra_crypt', 'scenario')->all();

        return match ($this->scenario) {
            'no_extra_crypt' => null,
            'extra_crypt_passwd_id_3' => ['type' => 'password_shadow', 'params' => ['passwd_id' => 3]],
            default => $byScenario[$this->scenario] ?? $byScenario['passwd_id_2'],
        };
    }

    private function handle(Request $request): Response
    {
        $path = $request->getUri()->getPath();
        $this->paths[] = $path;
        $this->contentTypes[] = (string) $request->getHeader('content-type');
        $body = $request->getBody()->buffer();

        if ($this->scenario === 'silent') {
            $this->stopped->getFuture()->await();

            return new Response(500);
        }

        if ($path === '/') {
            $login = json_decode($body, true);
            $subMethod = (string) ($login['params']['sub_method'] ?? '');
            $redacted = $login;
            foreach (['user_random', 'user_share', 'user_confirm'] as $k) {
                if (isset($redacted['params'][$k])) {
                    $redacted['params'][$k] = '{'.$k.'}';
                }
            }
            $this->subMethods[] = $subMethod;
            $this->loginBodies[] = json_encode(self::sorted($redacted), JSON_UNESCAPED_SLASHES);

            return match ($subMethod) {
                'discover' => self::json(str_starts_with($this->scenario, 'discover_code_')
                    ? ['error_code' => (int) substr($this->scenario, 14)]
                    : ['error_code' => 0, 'result' => $this->discoverAnswer()]),
                'pake_register' => $this->register($login['params']),
                'pake_share' => $this->share($login['params']),
                default => self::json(['error_code' => -40210]),
            };
        }

        if ($path === '/stok='.self::STOK.'/ds') {
            return $this->request($body);
        }

        return new Response(404);
    }

    private function discoverAnswer(): array
    {
        $tpap = match ($this->scenario) {
            'discover_pake_0' => ['tls' => 0, 'dac' => 0, 'noc' => 0, 'pake' => [0], 'port' => $this->port()],
            'discover_tls_2' => ['tls' => 2, 'dac' => 0, 'noc' => 0, 'pake' => [2], 'port' => $this->port()],
            'discover_unreadable_tpap' => ['tls' => 0, 'pake' => [2]],
            default => ['tls' => 0, 'dac' => 1, 'noc' => 1, 'pake' => [2], 'port' => $this->port()],
        };

        return ['sub_method' => 'discover', 'tpap_preferred' => true, 'mac' => 'AABBCCDDEE01', 'tpap' => $tpap];
    }

    private function register(array $params): Response
    {
        if (preg_match('/^register_code_(-?\d+)$/', $this->scenario, $m) === 1) {
            return self::json(['error_code' => (int) $m[1]]);
        }

        switch ($this->scenario) {
            case 'register_500':
                return new Response(500);
            case 'register_not_json':
                return new Response(200, [], 'not json');
            case 'register_no_result':
                return self::json(['error_code' => 0]);
        }

        $userRandom = base64_decode($params['user_random'], true);
        $devRandom = implode('', array_map(chr(...), range(0x40, 0x5F)));
        $salt = hex2bin(tpapVectors()['handshake']['salt']);
        $extra = $this->extraCrypt();
        // The device holds the transformed password; an unsupported transform still gets an answer.
        try {
            $credential = TpapSpake2p::credential($this->password, $extra);
        } catch (\Throwable) {
            $credential = $this->password;
        }
        [$w0, $w1] = TpapSpake2p::deriveW0W1($credential, $salt, self::ITERATIONS);
        $y = TpapSpake2p::randomScalar();
        $devShare = P256::encode(P256::add(P256::mul($y, P256::generator()), P256::mul($w0, P256::decode(hex2bin(TpapSpake2p::N)))));
        if ($this->scenario === 'bad_dev_share') {
            $devShare = "\x04".str_repeat("\x01", 64);
        }
        $this->session = ['w0' => $w0, 'w1' => $w1, 'y' => $y, 'context' => TpapSpake2p::context($userRandom, $devRandom), 'devShare' => $devShare];

        $result = [
            'dev_random' => base64_encode($devRandom),
            'dev_salt' => base64_encode($salt),
            'dev_share' => base64_encode($devShare),
            'cipher_suites' => $this->scenario === 'cipher_suite_2' ? 2 : 1,
            'iterations' => $this->scenario === 'iterations_0' ? 0 : self::ITERATIONS,
            'encryption' => 'aes_128_ccm',
        ];
        if ($extra !== null) {
            $result['extra_crypt'] = $extra;
        }

        return self::json(['error_code' => 0, 'result' => $result]);
    }

    private function share(array $params): Response
    {
        if (preg_match('/^share_code_(-?\d+)$/', $this->scenario, $m) === 1) {
            return self::json(['error_code' => (int) $m[1]]);
        }
        $s = $this->session;
        $share = base64_decode($params['user_share'], true);
        $userConfirm = base64_decode($params['user_confirm'], true);
        $x = P256::decode($share);
        if ($s === null || $x === null) {
            return self::json(['error_code' => -2203]);
        }
        $m = P256::decode(hex2bin(TpapSpake2p::M));
        $n = P256::decode(hex2bin(TpapSpake2p::N));
        $z = P256::mul($s['y'], P256::add($x, P256::negate(P256::mul($s['w0'], $m))));
        $v = P256::mul($s['y'], P256::mul($s['w1'], P256::generator()));
        $mainKey = hash('sha256', TpapSpake2p::transcript([
            $s['context'], '', '', P256::encode($m), P256::encode($n), $share, $s['devShare'],
            P256::encode($z), P256::encode($v), P256::scalarBytes($s['w0']),
        ]), true);
        $confirmKeys = hash_hkdf('sha256', $mainKey, 64, 'ConfirmationKeys');
        $sharedKey = hash_hkdf('sha256', $mainKey, 32, 'SharedKey');
        // A wrong password shows as a user_confirm the device cannot check.
        if (! hash_equals(hash_hmac('sha256', $s['devShare'], substr($confirmKeys, 0, 32), true), $userConfirm)) {
            return self::json(['error_code' => -2203]);
        }
        $devConfirm = hash_hmac('sha256', $share, substr($confirmKeys, 32), true);
        if ($this->scenario === 'bad_dev_confirm') {
            $devConfirm[0] = chr(ord($devConfirm[0]) ^ 1);
        }
        $this->cipher = new TpapCipher($sharedKey, self::START_SEQ);

        return self::json(['error_code' => 0, 'result' => [
            'dev_confirm' => base64_encode($devConfirm), 'stok' => self::STOK, 'start_seq' => self::START_SEQ,
        ]]);
    }

    private function request(string $body): Response
    {
        if (preg_match('/^request_plain_code_(-?\d+)$/', $this->scenario, $m) === 1) {
            return self::json(['error_code' => (int) $m[1]]);
        }
        if ($this->scenario === 'request_403') {
            return new Response(403);
        }
        if ($this->scenario === 'request_500') {
            return new Response(500);
        }
        if ($this->cipher === null || strlen($body) < 20) {
            return new Response(400);
        }
        $seq = unpack('N', $body)[1];
        $seq = $seq >= 0x80000000 ? $seq - 0x100000000 : $seq;
        $plain = $this->cipher->decrypt($seq, $body);
        $this->requestPlains[] = $plain;
        $this->requestSeqs[] = $seq;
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

        return new Response(200, [], $this->cipher->encryptAt($seq, json_encode($answer, JSON_UNESCAPED_SLASHES)));
    }

    /** @return array<string, mixed> */
    private function info(): array
    {
        $info = $this->deviceInfo
            ?? json_decode(tpapVectors()['handshake']['exchanges'][0]['response_plain'], true)['result'];
        if ($this->scenario === 'bad_mac') {
            $info['mac'] = 'not-a-mac';
        }

        return $info;
    }

    private static function json(array $answer): Response
    {
        return new Response(200, ['content-type' => 'application/json'], json_encode($answer, JSON_UNESCAPED_SLASHES));
    }

    private static function sorted(mixed $value): mixed
    {
        if (! is_array($value)) {
            return $value;
        }
        if (! array_is_list($value)) {
            ksort($value, SORT_STRING);
        }

        return array_map(self::sorted(...), $value);
    }
}
