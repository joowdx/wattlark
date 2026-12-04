<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use Amp\Cancellation;
use Amp\CancelledException;
use Amp\CompositeCancellation;
use Amp\DeferredCancellation;
use Amp\NullCancellation;
use Amp\Socket\BindContext;
use Amp\Socket\InternetAddress;
use Amp\Socket\ResourceUdpSocket;
use Amp\Socket\SocketException;
use Amp\TimeoutCancellation;
use App\Domain\Mac;
use App\Domain\MacError;
use App\Drivers\Credentials;
use App\Drivers\DiscoveredPlug;
use App\Drivers\Discoverer;
use App\Drivers\DriverError;
use App\Drivers\DriverErrorKind;
use Closure;
use Throwable;

use function Amp\async;
use function Amp\delay;
use function Amp\Future\awaitAll;
use function Amp\Socket\bindUdpSocket;

/**
 * UDP 20002 discovery of Tapo energy-monitoring plugs: port of tapo.rs `TapoDiscoverer` over
 * tapo 0.13.0 DeviceDiscovery. Non-blocking on the Revolt loop: the probe is resent every 3 s,
 * replies are read until the timeout (or until the unicast target answers), and each reply is
 * logged in to in its own fiber with a 5 s HTTP timeout.
 *
 * A plug that announces TPAP (Third-Party Compatibility off) is returned from its reply, since
 * TPAP is not ported; polling it then fails with "plug needs Third-Party Compatibility on".
 */
final class TapoDiscoverer implements Discoverer
{
    public const int PORT = 20002;

    private const float INTERVAL_S = 3.0;

    /** The crate client's request timeout during discovery. */
    private const float HTTP_TIMEOUT_S = 5.0;

    /** @var Closure(string, Credentials, float, bool): TapoTransport */
    private readonly Closure $transports;

    /**
     * @param  int  $port  UDP port the probe goes to (tests use a loopback port)
     * @param  (Closure(string $address, Credentials, float $timeoutS, bool $discoverTpap): TapoTransport)|null  $transports
     */
    public function __construct(private readonly int $port = self::PORT, ?Closure $transports = null)
    {
        $this->transports = $transports ?? static fn (string $address, Credentials $c, float $timeoutS, bool $discoverTpap): TapoTransport => new KlapTransport($address, $c, $timeoutS, $discoverTpap);
    }

    public function discover(string $target, Credentials $credentials, int $timeoutMs): array
    {
        $packed = @inet_pton($target);
        if ($packed === false || filter_var($target, FILTER_VALIDATE_IP) === false) {
            throw DriverError::protocol('invalid IP address syntax');
        }
        $seconds = max(1, min(60, intdiv(max(0, $timeoutMs), 1000)));

        try {
            $socket = bindUdpSocket(strlen($packed) === 4 ? 'udp://0.0.0.0:0' : 'udp://[::]:0', (new BindContext)->withBroadcast());
        } catch (SocketException $e) {
            throw DriverError::protocol($e->getMessage());
        }

        $deadline = new TimeoutCancellation($seconds, 'Tapo discovery finished');
        $stop = new DeferredCancellation;
        $destination = new InternetAddress($target, $this->port);
        $sender = async($this->sendProbes(...), $socket, $destination, new CompositeCancellation($deadline, $stop->getCancellation()));

        $logins = [];
        $seen = [];
        try {
            while (true) {
                $datagram = $socket->receive($deadline);
                if ($datagram === null) {
                    break;
                }
                [$from, $data] = $datagram;
                if (isset($seen[$from->toString()])) {
                    continue;
                }
                $seen[$from->toString()] = true;
                $message = DiscoveryPacket::parseReply($data);
                $logins[] = async($this->examine(...), $from->getAddress(), $message, $credentials);
                if ($from->getAddressBytes() === $packed) {
                    break;
                }
            }
        } catch (CancelledException) {
            // the timeout: stop reading replies
        } finally {
            $stop->cancel();
            $sender->await();
            $socket->close();
        }

        [$errors, $results] = awaitAll($logins);
        $found = array_values(array_filter($results, static fn ($r) => $r instanceof DiscoveredPlug));
        $refused = in_array(true, $results, true);
        if ($errors !== []) {
            throw reset($errors);
        }
        if ($found === [] && $refused) {
            throw DriverError::auth();
        }

        return $found;
    }

    private function sendProbes(ResourceUdpSocket $socket, InternetAddress $destination, Cancellation $cancellation): void
    {
        try {
            $probe = DiscoveryPacket::newProbe();
            while (! $cancellation->isRequested()) {
                $socket->send($destination, $probe);
                delay(self::INTERVAL_S, cancellation: $cancellation);
            }
        } catch (CancelledException) {
            // finished
        } catch (Throwable) {
            // The crate reports a send failure as a stream error, which never counts as a refusal.
        }
    }

    /**
     * DiscoveryResult::new for one reply.
     *
     * @return DiscoveredPlug|bool the plug, true when it refused the credentials, false otherwise
     */
    private function examine(string $ip, mixed $message, Credentials $credentials): DiscoveredPlug|bool
    {
        $protocol = DiscoveryPacket::authProtocol($message);
        if ($protocol === DiscoveryPacket::TPAP) {
            return self::fromReply($ip, $message) ?? false;
        }
        if ($protocol === DiscoveryPacket::AES || $protocol === DiscoveryPacket::AES_SSL) {
            return false; // the crate rejects AES; HTTPS-only devices are cameras
        }

        $port = DiscoveryPacket::httpPort($message);
        $host = str_contains($ip, ':') ? "[$ip]" : $ip;
        $address = $port === null || $port === 80 ? $host : "$host:$port";
        try {
            $transport = ($this->transports)($address, $credentials, self::HTTP_TIMEOUT_S, $protocol === DiscoveryPacket::UNKNOWN);
            $transport->connect(new NullCancellation);
            $info = $transport->request(KlapTransport::GET_DEVICE_INFO, new NullCancellation);
        } catch (TapoError $e) {
            if ($e->kind === TapoErrorKind::TpapOnly) {
                return self::fromReply($ip, $message) ?? false;
            }

            return TapoP110Driver::mapError($e)->kind === DriverErrorKind::Auth;
        }

        $model = $info['model'] ?? $info['device_model'] ?? null;
        if (! is_string($model) || ! in_array($model, TapoP110Driver::MODELS, true)
            || ! is_string($info['mac'] ?? null) || ! is_string($info['ip'] ?? null)) {
            return false;
        }
        try {
            return new DiscoveredPlug((string) Mac::parse($info['mac']), $info['ip'], $model);
        } catch (MacError) {
            return false;
        }
    }

    /** A plug that takes only TPAP, from what its reply says: "P110M(EU)" is a P110M. */
    private static function fromReply(string $sourceIp, mixed $message): ?DiscoveredPlug
    {
        $result = is_array($message) && is_array($message['result'] ?? null) ? $message['result'] : [];
        $model = is_string($result['device_model'] ?? null) ? preg_replace('/\s*\(.*\)$/', '', $result['device_model']) : null;
        if (! in_array($model, TapoP110Driver::MODELS, true) || ! is_string($result['mac'] ?? null)) {
            return null;
        }
        $ip = is_string($result['ip'] ?? null) && filter_var($result['ip'], FILTER_VALIDATE_IP) !== false
            ? $result['ip']
            : $sourceIp;
        try {
            return new DiscoveredPlug((string) Mac::parse($result['mac']), $ip, $model);
        } catch (MacError) {
            return null;
        }
    }
}
