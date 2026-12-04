<?php

declare(strict_types=1);

namespace App\Recorder\NetDiag;

use App\Recorder\NetDiag;

/**
 * Local, cheap checks: the server's route to the plug, its default gateway, a ping of the
 * router, then a ping and a TCP 80 probe of the plug. Port of `OsNetDiag`.
 */
final readonly class OsNetDiag implements NetDiag
{
    public function __construct(private Runner $runner, private Os $os) {}

    /** The diagnoser for this machine. */
    public static function system(): self
    {
        return new self(new SystemRunner, Os::current());
    }

    public function diagnose(?string $plugIp): Diagnosis
    {
        if ($plugIp !== null && $this->runner->localIpFor($plugIp) === null) {
            return Diagnosis::serverOffline("server has no network route to {$plugIp}");
        }
        $gw = $this->gateway();
        if ($gw === null) {
            return Diagnosis::serverOffline('server has no default gateway');
        }
        if (! $this->ping($gw)) {
            return Diagnosis::routerUnreachable(
                "server could not reach its router {$gw} (server network or router down)"
            );
        }
        if ($plugIp === null) {
            return Diagnosis::plugUnreachable("router {$gw} answered; the plug's address is not known");
        }
        if ($this->ping($plugIp) || $this->runner->tcpProbe($plugIp, 80)) {
            return Diagnosis::plugAnswers("plug {$plugIp} answers but its API failed");
        }

        return Diagnosis::plugUnreachable(
            "router {$gw} answered, plug {$plugIp} did not (plug unpowered or off Wi-Fi)"
        );
    }

    private function gateway(): ?string
    {
        if ($this->os === Os::MacOs) {
            $out = $this->runner->run('route', ['-n', 'get', 'default']);

            return $out === null ? null : self::parseMacosGateway($out->stdout);
        }
        $table = $this->runner->readFile('/proc/net/route');

        return $table === null ? null : self::parseLinuxGateway($table);
    }

    private function ping(string $ip): bool
    {
        $args = $this->os === Os::MacOs
            ? ['-c', '1', '-t', '2', $ip]
            : ['-c', '1', '-W', '2', $ip];
        $out = $this->runner->run('ping', $args);

        return $out !== null && self::pingOk($out);
    }

    /** `gateway: 192.168.1.1` from `route -n get default`. */
    public static function parseMacosGateway(string $out): ?string
    {
        foreach (preg_split('/\r?\n/', $out) ?: [] as $line) {
            $line = trim($line);
            if (str_starts_with($line, 'gateway:')) {
                $g = trim(substr($line, strlen('gateway:')));
                if ($g !== '') {
                    return $g;
                }
            }
        }

        return null;
    }

    /** The default route's gateway from `/proc/net/route` (hex, little-endian). */
    public static function parseLinuxGateway(string $table): ?string
    {
        $lines = preg_split('/\r?\n/', $table) ?: [];
        foreach (array_slice($lines, 1) as $line) {
            $cols = preg_split('/\s+/', trim($line), -1, PREG_SPLIT_NO_EMPTY) ?: [];
            if (($cols[1] ?? null) !== '00000000') {
                continue;
            }
            $hex = $cols[2] ?? null;
            if ($hex === null || ! preg_match('/^[0-9A-Fa-f]{1,8}$/', $hex)) {
                continue;
            }
            $gw = (int) hexdec($hex);
            if ($gw === 0) {
                continue;
            }

            // Little-endian: the low byte is the first octet.
            return sprintf('%d.%d.%d.%d', $gw & 0xFF, ($gw >> 8) & 0xFF, ($gw >> 16) & 0xFF, ($gw >> 24) & 0xFF);
        }

        return null;
    }

    /**
     * True when ping exited cleanly and got at least one reply (macOS `1 packets received`,
     * Linux `1 received`).
     */
    public static function pingOk(CmdOutput $out): bool
    {
        if (! $out->success) {
            return false;
        }
        foreach (preg_split('/[,\n]/', $out->stdout) ?: [] as $part) {
            if (str_contains($part, 'received')) {
                $first = preg_split('/\s+/', trim($part), -1, PREG_SPLIT_NO_EMPTY)[0] ?? '';

                return ctype_digit($first) && (int) $first > 0;
            }
        }

        return false;
    }
}
