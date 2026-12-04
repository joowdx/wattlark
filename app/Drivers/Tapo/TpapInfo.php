<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

/**
 * How a device in TPAP mode wants to be logged in to: the `tpap` object it announces in
 * discovery or when asked (tapo 0.13.0 tpap_protocol.rs `TpapInfo`).
 */
final readonly class TpapInfo
{
    /** @param list<int> $pake */
    private function __construct(
        /** 0 plain HTTP, 1 TLS without certificate verification, 2 verified TLS. */
        public int $tls,
        public int $port,
        /** Passcode types: 0 the default passcode (setup mode), 2 the account password. */
        public array $pake,
        public int $dac,
    ) {}

    /** @throws TapoError when the object cannot be read */
    public static function fromAnnouncement(mixed $tpap): self
    {
        $unsupported = static fn () => TapoError::unsupportedTpap('tpap: '.TpapSpake2p::serdeJson($tpap));
        if (! is_array($tpap) || ($tpap !== [] && array_is_list($tpap))) {
            throw $unsupported();
        }
        // serde: tls, pake and dac default when missing, port is required.
        $tls = array_key_exists('tls', $tpap) ? $tpap['tls'] : 0;
        $dac = array_key_exists('dac', $tpap) ? $tpap['dac'] : 0;
        $pake = array_key_exists('pake', $tpap) ? $tpap['pake'] : [];
        $port = $tpap['port'] ?? null;
        if (! is_int($tls) || ! is_int($dac) || ! is_int($port) || $port < 0 || $port > 0xFFFF
            || ! is_array($pake) || ! array_is_list($pake) || array_filter($pake, is_int(...)) !== $pake) {
            throw $unsupported();
        }

        return new self($tls, $port, $pake, $dac);
    }

    /**
     * parse_discover_response(): the TPAP info of an answer to the discover, or null for a
     * device that is not in TPAP mode.
     *
     * @throws TapoError when the device has locked itself (-2101) or announces TPAP unreadably
     */
    public static function parseDiscoverResponse(mixed $answer): ?self
    {
        if (! is_array($answer) || ! is_int($answer['error_code'] ?? null)) {
            return null;
        }
        if ($answer['error_code'] === -2101) {
            throw TapoError::fromErrorCode(-2101);
        }
        if ($answer['error_code'] !== 0) {
            return null;
        }
        $tpap = is_array($answer['result'] ?? null) ? ($answer['result']['tpap'] ?? null) : null;
        if (! is_array($tpap) || ($tpap !== [] && array_is_list($tpap))) {
            return null;
        }

        return self::fromAnnouncement($tpap);
    }

    public static function discoverJson(): string
    {
        return json_encode(['method' => 'login', 'params' => ['sub_method' => 'discover']], JSON_THROW_ON_ERROR);
    }

    /**
     * The URL of TPAP requests: the announced port, unless the address names one (a forwarded
     * port the device does not know about).
     *
     * @throws TapoError for verified TLS, which is not supported
     */
    public function url(string $address): string
    {
        $scheme = match ($this->tls) {
            0 => 'http',
            1 => 'https',
            default => throw TapoError::unsupportedTpap("tls: {$this->tls}"),
        };

        return preg_match('/:\d+$/', $address) === 1 ? "$scheme://$address" : "$scheme://$address:{$this->port}";
    }

    /** @throws TapoError unless the device takes the account password and not the default passcode */
    public function passcodeType(): string
    {
        if (in_array(2, $this->pake, true) && ! in_array(0, $this->pake, true)) {
            return 'userpw';
        }

        throw TapoError::unsupportedTpap('pake: ['.implode(', ', $this->pake).']');
    }
}
