<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use Amp\Cancellation;
use App\Drivers\Credentials;

/**
 * TPAP, ported from tapo 0.13.0 tpap_protocol.rs for Smart devices logged in to with the account
 * password: a SPAKE2+ login (pake_register, pake_share) over JSON, then AES-128-CCM requests to
 * {url}/stok={stok}/ds. TapoProtocol prefers it whenever the device takes it.
 *
 * Like the crate, a session is never refreshed here: an expired one fails the request with an
 * Unauthorized error, and the caller drops the transport and connects a new one.
 */
final class TpapTransport implements TapoTransport
{
    private const int CIPHER_SUITE = 1;

    private const string ENCRYPTION = 'aes_128_ccm';

    private const int MAX_ITERATIONS = 100_000;

    private ?TpapCipher $cipher = null;

    private ?string $requestUrl = null;

    /** @param  string  $address  ip or ip:port; a port here overrides the announced one */
    public function __construct(
        private readonly TpapInfo $info,
        private readonly string $address,
        private readonly Credentials $credentials,
        private readonly TapoHttp $http,
    ) {}

    /**
     * TpapProtocol::discover(): asks a device at http://{address}/ whether it is in TPAP mode.
     * Only a connect error or a timeout fails it; any other failure means "not TPAP".
     *
     * @throws TapoError
     */
    public static function discover(TapoHttp $http, string $address, Cancellation $cancellation): ?TpapInfo
    {
        try {
            [$status, $body] = $http->post('http://'.$address.'/', TpapInfo::discoverJson(), ['content-type' => 'application/json'], $cancellation);
        } catch (TapoError $e) {
            if ($e->kind === TapoErrorKind::HttpConnect || $e->kind === TapoErrorKind::HttpTimeout) {
                throw $e;
            }

            return null;
        }
        if ($status < 200 || $status > 299) {
            return null;
        }
        $answer = json_decode($body, true);

        return $answer === null ? null : TpapInfo::parseDiscoverResponse($answer);
    }

    /** The pake_register body, with keys in serde's order. */
    public static function registerRequest(string $passcodeType, string $userRandom): string
    {
        return self::json(['method' => 'login', 'params' => [
            'cipher_suites' => [self::CIPHER_SUITE],
            'encryption' => [self::ENCRYPTION],
            'passcode_type' => $passcodeType,
            'sub_method' => 'pake_register',
            'user_random' => base64_encode($userRandom),
            // Always the `admin` user, never the account email.
            'username' => md5('admin'),
        ]]);
    }

    /** The pake_share body; no dac_nonce, as in the crate. */
    public static function shareRequest(TpapProof $proof): string
    {
        return self::json(['method' => 'login', 'params' => [
            'sub_method' => 'pake_share',
            'user_confirm' => base64_encode($proof->confirm),
            'user_share' => base64_encode($proof->share),
        ]]);
    }

    public static function requestPath(string $stok): string
    {
        return '/stok='.$stok.'/ds';
    }

    /**
     * RegisterResult::validate().
     *
     * @return array{devRandom: string, salt: string, devShare: string, iterations: int, extraCrypt: mixed}
     *
     * @throws TapoError
     */
    public static function registration(array $result): array
    {
        foreach (['dev_random' => 'string', 'dev_salt' => 'string', 'dev_share' => 'string', 'cipher_suites' => 'int', 'iterations' => 'int', 'encryption' => 'string'] as $field => $type) {
            if (! array_key_exists($field, $result)) {
                throw TapoError::serde("missing field `$field`");
            }
            if (get_debug_type($result[$field]) !== $type) {
                throw TapoError::serde("invalid type for field `$field`, expected $type");
            }
        }
        if ($result['cipher_suites'] !== self::CIPHER_SUITE) {
            throw TapoError::responseError("The device picked cipher suite {$result['cipher_suites']}, which is not supported");
        }
        if ($result['encryption'] !== self::ENCRYPTION) {
            throw TapoError::responseError("The device picked the `{$result['encryption']}` encryption, which is not supported");
        }
        if ($result['iterations'] < 1 || $result['iterations'] > self::MAX_ITERATIONS) {
            throw TapoError::responseError(sprintf('The device asks for %d PBKDF2 iterations, which is outside of 1 to %d', $result['iterations'], self::MAX_ITERATIONS));
        }
        $devRandom = self::base64('dev_random', $result['dev_random']);
        if (strlen($devRandom) !== 32) {
            throw TapoError::responseError(sprintf("The device's `dev_random` of %d bytes is not 32 bytes long", strlen($devRandom)));
        }

        return [
            'devRandom' => $devRandom,
            'salt' => self::base64('dev_salt', $result['dev_salt']),
            'devShare' => self::base64('dev_share', $result['dev_share']),
            'iterations' => $result['iterations'],
            'extraCrypt' => $result['extra_crypt'] ?? null,
        ];
    }

    public function connect(Cancellation $cancellation): void
    {
        $this->cipher = null;
        $this->requestUrl = null;
        $url = $this->info->url($this->address);
        $passcodeType = $this->info->passcodeType();
        $userRandom = random_bytes(32);

        $registration = self::registration($this->login($url, 'pake_register', self::registerRequest($passcodeType, $userRandom), $cancellation));
        $credential = TpapSpake2p::credential($this->credentials->exposePassword(), $registration['extraCrypt']);
        $proof = TpapSpake2p::prove($credential, $registration['salt'], $registration['iterations'], $userRandom,
            $registration['devRandom'], $registration['devShare']);

        try {
            $share = $this->login($url, 'pake_share', self::shareRequest($proof), $cancellation);
        } catch (TapoError $e) {
            // A camera answers a wrong password with SESSION_EXPIRED.
            throw $e->subKind === 'SESSION_EXPIRED' ? TapoError::tpapCredentials() : $e;
        }
        foreach (['dev_confirm' => 'string', 'stok' => 'string', 'start_seq' => 'int'] as $field => $type) {
            if (get_debug_type($share[$field] ?? null) !== $type) {
                throw TapoError::serde("missing or invalid field `$field`");
            }
        }
        if ($share['start_seq'] < -0x80000000 || $share['start_seq'] > 0x7FFFFFFF) {
            throw TapoError::serde('invalid value for field `start_seq`, expected i32');
        }
        if (! $proof->verify(self::base64('dev_confirm', $share['dev_confirm']))) {
            throw TapoError::tpapHashMismatch();
        }

        $this->cipher = new TpapCipher($proof->sharedKey, $share['start_seq']);
        $this->requestUrl = $url.self::requestPath($share['stok']);
    }

    public function request(string $method, Cancellation $cancellation): array
    {
        if ($this->cipher === null || $this->requestUrl === null) {
            throw TapoError::other('TPAP session not initialized (login first)');
        }
        [$payload, $seq] = $this->cipher->encrypt(TapoJson::request($method));
        [$status, $body] = $this->http->post($this->requestUrl, $payload, ['content-type' => 'application/octet-stream'], $cancellation);
        if ($status === 401 || $status === 403) {
            throw TapoError::sessionExpired('SESSION_TIMEOUT');
        }
        if ($status < 200 || $status > 299) {
            throw TapoError::httpError($status, 'Request failed');
        }

        // Decrypt first and look for JSON second: a ciphertext starts with `{` whenever the
        // first byte of its sequence number is 0x7B.
        try {
            $plain = $this->cipher->decrypt($seq, $body);
        } catch (TapoError $e) {
            // A device that no longer knows the session answers with an error_code in plain JSON.
            $code = json_decode($body, true)['error_code'] ?? null;
            throw is_int($code) && $code !== 0
                ? TapoError::sessionExpired('TPAP_SESSION_INVALID')
                : TapoError::responseError('The response could not be decrypted: '.$e->getMessage());
        }

        return TapoJson::result($plain);
    }

    /**
     * One login step: POST the body to {url}/ and return its result (LoginResponse::into_result).
     *
     * @return array<string, mixed>
     *
     * @throws TapoError
     */
    private function login(string $url, string $subMethod, string $body, Cancellation $cancellation): array
    {
        $url .= '/';
        [$status, $content] = $this->http->post($url, $body, ['content-type' => 'application/json'], $cancellation);
        if ($status < 200 || $status > 299) {
            throw TapoError::httpError($status, "$subMethod failed");
        }
        $response = json_decode($content, true);
        if (! is_array($response) || array_is_list($response) || ! is_int($response['error_code'] ?? null)) {
            throw TapoError::httpDecode($url);
        }
        if ($response['error_code'] !== 0) {
            throw TapoError::fromErrorCode($response['error_code']);
        }
        $result = $response['result'] ?? null;
        if ($result === null) {
            throw TapoError::emptyResult();
        }
        if (! is_array($result) || ($result !== [] && array_is_list($result))) {
            throw TapoError::serde("invalid type: expected the $subMethod result");
        }

        return $result;
    }

    private static function base64(string $field, string $value): string
    {
        $bytes = base64_decode($value, true);
        if ($bytes === false || ($value !== '' && base64_encode($bytes) !== $value)) {
            throw TapoError::responseError("The device's `$field` is not valid base64");
        }

        return $bytes;
    }

    private static function json(array $body): string
    {
        return json_encode($body, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES);
    }
}
