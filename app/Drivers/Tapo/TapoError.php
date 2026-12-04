<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use RuntimeException;
use Throwable;

/**
 * A failure of the Tapo protocol, as `tapo::Error` 0.13.0 reports it. The message is the crate's
 * Display text, which TapoP110Driver::mapError() carries into a Protocol detail.
 */
final class TapoError extends RuntimeException
{
    private const string LOGIN = 'Please verify that your email and password are correct - both are case-sensitive.';

    private const string SESSION_EXPIRED = 'Session has expired. Re-authentication is required.';

    private const string FORBIDDEN = 'The device refused the KLAP login. Turn Third-Party Compatibility off in the Tapo app so that the device switches to TPAP, then connect to the device again, which picks TPAP up. If another integration needs the option on, try switching it off and then back on again. You can find this option by navigating to Me > Third-Party Services in the app.';

    private const string HASH_MISMATCH = 'The device response did not match the challenge issued by the library. Make sure that your email and password are correct - both are case-sensitive. Before adding a new device, disconnect any existing TP-Link/Tapo devices on the network. The TP-Link Simple Setup (TSS) protocol, which shares credentials from previously configured devices, may interfere with authentication. If the problem continues, perform a factory reset on the new device and add it again with no other TP-Link devices active during setup.';

    private const string TPAP_CREDENTIALS = 'Please verify that your password is correct - it is case-sensitive. The device locks itself after too many failed logins, so do not retry in a loop.';

    private const string TPAP_HASH_MISMATCH = 'The device accepted the login but its response did not match the challenge issued by the library, so the device could not prove that it knows the password as well.';

    private const string TPAP_AUTH_ATTEMPTS_LIMIT = 'The device has locked itself after too many failed logins and refuses even a correct password. Verify that your email and password are those of the TP-Link account the device is registered to, and wait a while before trying again. Retrying keeps the device locked.';

    /** error_kind() of tapo 0.13.0 responses/tapo_response.rs; any other code is UNKNOWN. */
    private const array ERROR_KINDS = [
        -1002 => 'UNKNOWN_METHOD', -1003 => 'JSON_DECODE_FAIL', -1004 => 'JSON_ENCODE_FAIL',
        -1008 => 'PARAMS', -1010 => 'PUBLIC_KEY', -1501 => 'LOGIN', 9999 => 'SESSION_TIMEOUT',
        -1802 => 'SCHEDULE_FULL', -1803 => 'SCHEDULE_CONFLICT', -1805 => 'SCHEDULE_INDEX',
        -2101 => 'TPAP_AUTH_ATTEMPTS_LIMIT', -2201 => 'TPAP_CIPHER_SUITES_UNSUPPORTED',
        -2202 => 'TPAP_PASSCODE_TYPE_UNSUPPORTED', -2203 => 'TPAP_CREDENTIALS', -2402 => 'TPAP_SESSION_INVALID',
        -40106 => 'UNSUPPORTED_METHOD', -40109 => 'ONE_SECOND_REPEAT_REQUEST', -40203 => 'BIND_SENSOR_EXISTS',
        -40210 => 'PROTOCOL_FORMAT_ERROR', 40210 => 'PROTOCOL_FORMAT_ERROR', -40211 => 'MISSING_NECESSARY_PARAMS',
        -40321 => 'IP_CONFLICT', -40401 => 'SESSION_EXPIRED', -40404 => 'DEVICE_BLOCKED', -40405 => 'DEVICE_FACTORY',
        -40406 => 'OUT_OF_LIMIT', -40407 => 'OTHER_ERROR', -40408 => 'SYSTEM_BLOCKED', -40409 => 'NONCE_EXPIRED',
        -40412 => 'HOMEKIT_LOGIN_FAIL', -40413 => 'INVALID_NONCE', -40414 => 'NEED_LOGIN_BY_LOCAL_PASSWORD',
        -60506 => 'LOCAL_ACCOUNT_OLD_PWD_ERROR', -69051 => 'DIAGNOSE_TYPE_NOT_SUPPORT', -69052 => 'DIAGNOSE_TASK_FULL',
        -69053 => 'DIAGNOSE_TASK_BUSY', -69055 => 'DIAGNOSE_INTERNAL_ERROR', -69056 => 'DIAGNOSE_ID_NOT_FOUND',
        -69057 => 'DIAGNOSE_TASK_NULL', -69060 => 'CLOUD_LINK_DOWN', -69061 => 'ONVIF_SET_WRONG_TIME',
        -69062 => 'CLOUD_NTP_NO_RESPONSE', -69063 => 'CLOUD_GET_WRONG_TIME', -69064 => 'SNTP_SRV_NO_RESPONSE',
        -69065 => 'SNTP_GET_WRONG_TIME', -69076 => 'LINK_UNCONNECTED', -69077 => 'WIFI_SIGNAL_WEAK',
        -69078 => 'LOCAL_NETWORK_POOR', -69079 => 'CLOUD_NETWORK_POOR', -69080 => 'INTER_NETWORK_POOR',
        -69081 => 'DNS_TIMEOUT', -69082 => 'DNS_ERROR', -69083 => 'PING_NO_RESPONSE', -69084 => 'DHCP_MULTI_SERVER',
        -69085 => 'DHCP_ERROR', -69094 => 'STREAM_SESSION_CLOSE', -69095 => 'STREAM_BITRATE_EXCEPTION',
        -69096 => 'STREAM_FULL', -69097 => 'STREAM_NO_INTERNET', -71105 => 'PLAYBACK_SEARCH_FAILED',
        -71114 => 'STORAGE_NOT_EXIST', -71115 => 'STORAGE_SD_LOADING', -72101 => 'HARDWIRED_NOT_FOUND',
        -80101 => 'ENCRYPT_NOT_SUPPORT', -90000 => 'FFS_NONE_PWD', -90001 => 'TSS_NONE_PWD', 40108 => 'TIMEOUT_ERROR',
    ];

    private function __construct(
        public readonly TapoErrorKind $kind,
        string $message,
        /** The Unauthorized kind, or the DeviceError kind name. */
        public readonly ?string $subKind = null,
        /** The device error_code, for DeviceError and Unauthorized from a code. */
        public readonly ?int $errorCode = null,
        ?Throwable $previous = null,
    ) {
        parent::__construct($message, 0, $previous);
    }

    /** validate_response(): a nonzero error_code as the crate classifies it. */
    public static function fromErrorCode(int $code): self
    {
        $kind = self::ERROR_KINDS[$code] ?? 'UNKNOWN';

        return match ($kind) {
            'LOGIN' => self::unauthorized($kind, self::LOGIN, $code),
            'TPAP_CREDENTIALS' => self::unauthorized($kind, self::TPAP_CREDENTIALS, $code),
            'TPAP_AUTH_ATTEMPTS_LIMIT' => self::unauthorized($kind, self::TPAP_AUTH_ATTEMPTS_LIMIT, $code),
            'SESSION_TIMEOUT', 'SESSION_EXPIRED' => self::unauthorized($kind, self::SESSION_EXPIRED, $code),
            default => new self(TapoErrorKind::DeviceError, "Device error $code: $kind", $kind, $code),
        };
    }

    /** handshake1 answered 403: the plug has Third-Party Compatibility off (TPAP only). */
    public static function forbidden(): self
    {
        return self::unauthorized('FORBIDDEN', self::FORBIDDEN);
    }

    public static function hashMismatch(): self
    {
        return self::unauthorized('HASH_MISMATCH', self::HASH_MISMATCH);
    }

    /** pake_share: dev_confirm is not the HMAC the client expects. */
    public static function tpapHashMismatch(): self
    {
        return self::unauthorized('TPAP_HASH_MISMATCH', self::TPAP_HASH_MISMATCH);
    }

    public static function tpapCredentials(): self
    {
        return self::unauthorized('TPAP_CREDENTIALS', self::TPAP_CREDENTIALS);
    }

    public static function sessionExpired(string $kind): self
    {
        return self::unauthorized($kind, self::SESSION_EXPIRED);
    }

    public static function emptyResult(): self
    {
        return new self(TapoErrorKind::EmptyResult, 'Unexpected empty result');
    }

    public static function httpError(int $status, string $description): self
    {
        return new self(TapoErrorKind::HttpError, "HTTP error $status: $description", errorCode: $status);
    }

    public static function responseError(string $description): self
    {
        return new self(TapoErrorKind::ResponseError, "Response error: $description");
    }

    public static function serde(string $message, ?Throwable $previous = null): self
    {
        return new self(TapoErrorKind::Serde, $message, previous: $previous);
    }

    /** reqwest's texts, with the URL as reqwest writes it (a bare host gets a trailing slash). */
    public static function httpTimeout(string $url, ?Throwable $previous = null): self
    {
        return new self(TapoErrorKind::HttpTimeout, 'error sending request for url ('.self::url($url).')', previous: $previous);
    }

    public static function httpConnect(string $url, ?Throwable $previous = null): self
    {
        return new self(TapoErrorKind::HttpConnect, 'error sending request for url ('.self::url($url).')', previous: $previous);
    }

    public static function httpRequest(string $url, ?Throwable $previous = null): self
    {
        return new self(TapoErrorKind::HttpRequest, 'error sending request for url ('.self::url($url).')', previous: $previous);
    }

    public static function httpBody(string $url, ?Throwable $previous = null): self
    {
        return new self(TapoErrorKind::HttpBody, 'request or response body error for url ('.self::url($url).')', previous: $previous);
    }

    /** reqwest's json() on a body that is not the expected JSON. */
    public static function httpDecode(string $url, ?Throwable $previous = null): self
    {
        return new self(TapoErrorKind::HttpDecode, 'error decoding response body for url ('.self::url($url).')', previous: $previous);
    }

    /** Error::unsupported_tpap(): a TPAP variant (setup mode, verified TLS, …) that is not ported. */
    public static function unsupportedTpap(string $detail): self
    {
        return new self(TapoErrorKind::UnsupportedProtocol, "Unsupported protocol: TPAP: The device uses a variant of the TPAP protocol that is not supported yet ($detail). On some devices, turning on Third-Party Compatibility in the Tapo app (Me > Third-Party Services) switches the device to a protocol that is supported. If that does not help, please open an issue with this message and the device model.");
    }

    public static function other(string $message, ?Throwable $previous = null): self
    {
        return new self(TapoErrorKind::Other, $message, previous: $previous);
    }

    private static function unauthorized(string $kind, string $description, ?int $code = null): self
    {
        return new self(TapoErrorKind::Unauthorized, "Unauthorized: $kind: $description", $kind, $code);
    }

    private static function url(string $url): string
    {
        return preg_match('~^[a-z]+://[^/]+$~', $url) === 1 ? $url.'/' : $url;
    }
}
