<?php

declare(strict_types=1);

namespace App\Recorder\NetDiag;

use Amp\Process\Process;
use Amp\Socket\ConnectContext;
use Amp\TimeoutCancellation;
use Throwable;

use function Amp\ByteStream\buffer;
use function Amp\Socket\connect;

/** Runs real commands with a short timeout. */
final class SystemRunner implements Runner
{
    private const float COMMAND_TIMEOUT_S = 4.0;

    private const float TCP_TIMEOUT_S = 2.0;

    public function run(string $program, array $args): ?CmdOutput
    {
        $process = null;
        try {
            $process = Process::start([$program, ...$args]);
            $process->getStdin()->close();
            $cancel = new TimeoutCancellation(self::COMMAND_TIMEOUT_S);
            $stdout = buffer($process->getStdout(), $cancel);
            $code = $process->join($cancel);

            return new CmdOutput($code === 0, $stdout);
        } catch (Throwable) {
            if ($process?->isRunning()) {
                try {
                    $process->kill();
                } catch (Throwable) {
                }
            }

            return null;
        }
    }

    public function readFile(string $path): ?string
    {
        $text = @file_get_contents($path);

        return $text === false ? null : $text;
    }

    public function tcpProbe(string $ip, int $port): bool
    {
        try {
            $socket = connect("tcp://{$ip}:{$port}", (new ConnectContext)->withConnectTimeout(self::TCP_TIMEOUT_S));
            $socket->close();

            return true;
        } catch (Throwable) {
            return false;
        }
    }

    /** A connected UDP socket picks a source address without sending anything. */
    public function localIpFor(string $ip): ?string
    {
        if (filter_var($ip, FILTER_VALIDATE_IP, FILTER_FLAG_IPV4) === false) {
            return null;
        }
        $s = @socket_create(AF_INET, SOCK_DGRAM, SOL_UDP);
        if ($s === false) {
            return null;
        }
        try {
            if (! @socket_connect($s, $ip, 80)) {
                return null;
            }
            $local = '';
            if (! @socket_getsockname($s, $local) || $local === '' || $local === '0.0.0.0') {
                return null;
            }

            return $local;
        } finally {
            socket_close($s);
        }
    }
}
