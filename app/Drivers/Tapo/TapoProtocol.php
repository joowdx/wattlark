<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use Amp\Cancellation;
use Amp\Http\Client\HttpClient;
use App\Drivers\Credentials;

/**
 * Picks the transport at login, as tapo 0.13.0 tapo_protocol.rs does: TPAP whenever the device
 * takes it, KLAP otherwise. A failed TPAP login fails; it never falls back to KLAP.
 */
final class TapoProtocol implements TapoTransport
{
    private readonly TapoHttp $http;

    private ?TapoTransport $transport = null;

    /**
     * @param  string  $host  ip or ip:port; IPv6 in brackets
     * @param  ?int  $httpPort  the web server port a discovery reply announced, for KLAP and the discover
     * @param  string|TpapInfo  $hint  DiscoveryPacket::KLAP or UNKNOWN, or the TPAP a reply announced
     */
    public function __construct(
        private readonly string $host,
        private readonly Credentials $credentials,
        float $timeoutS,
        private readonly ?int $httpPort = null,
        private readonly string|TpapInfo $hint = DiscoveryPacket::UNKNOWN,
        ?HttpClient $client = null,
    ) {
        $this->http = new TapoHttp($timeoutS, $client);
    }

    public function connect(Cancellation $cancellation): void
    {
        $this->transport = null;
        $web = $this->httpPort !== null && $this->httpPort !== 80 ? "{$this->host}:{$this->httpPort}" : $this->host;
        $info = match (true) {
            $this->hint instanceof TpapInfo => $this->hint,
            $this->hint === DiscoveryPacket::KLAP => null,
            default => TpapTransport::discover($this->http, $web, $cancellation),
        };
        $transport = $info === null
            ? new KlapTransport($web, $this->credentials, $this->http)
            : new TpapTransport($info, $this->host, $this->credentials, $this->http);
        $transport->connect($cancellation);
        $this->transport = $transport;
    }

    public function request(string $method, Cancellation $cancellation): array
    {
        if ($this->transport === null) {
            throw TapoError::other('Tapo session not initialized (login first)');
        }

        return $this->transport->request($method, $cancellation);
    }

    /** DiscoveryPacket::TPAP or KLAP once connected, else null. */
    public function protocol(): ?string
    {
        return match (true) {
            $this->transport instanceof TpapTransport => DiscoveryPacket::TPAP,
            $this->transport instanceof KlapTransport => DiscoveryPacket::KLAP,
            default => null,
        };
    }
}
