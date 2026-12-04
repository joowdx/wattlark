<?php

declare(strict_types=1);

namespace App\Recorder\NetDiag;

/** The operating system, as far as the diagnoser cares. */
interface Runner
{
    /**
     * Runs a program; null if it could not be started or timed out.
     *
     * @param  list<string>  $args
     */
    public function run(string $program, array $args): ?CmdOutput;

    public function readFile(string $path): ?string;

    /** True if a TCP connection to `ip:port` opens. */
    public function tcpProbe(string $ip, int $port): bool;

    /** The source address the server would use to reach `ip`, or null without a route. */
    public function localIpFor(string $ip): ?string;
}
