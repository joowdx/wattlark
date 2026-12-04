<?php

declare(strict_types=1);

namespace App\Console\Commands\Serve;

use RuntimeException;

/** A web child made of OS processes started with `proc_open` (no shell). */
final class ProcessWebChild implements WebChild
{
    /** @var list<array{proc: resource, pid: int, exit: ?int}> */
    private array $procs = [];

    /**
     * @param  non-empty-list<list<string>>  $commands  one process per command
     * @param  array<string, string>|null  $env  null inherits this process's environment
     * @param  bool  $signalWorkers  also signal each process's own children (`php -S` workers
     *                               outlive their master on SIGTERM and keep the port)
     */
    public static function spawn(array $commands, ?string $cwd = null, ?array $env = null, bool $signalWorkers = false): self
    {
        $child = new self($signalWorkers);
        foreach ($commands as $command) {
            // stdout and stderr go where ours go (the service manager's log).
            $proc = proc_open($command, [0 => ['file', '/dev/null', 'r'], 1 => STDOUT, 2 => STDERR], $pipes, $cwd, $env);
            if ($proc === false) {
                $child->kill();
                throw new RuntimeException('cannot start '.$command[0]);
            }
            $child->procs[] = ['proc' => $proc, 'pid' => proc_get_status($proc)['pid'], 'exit' => null];
        }

        return $child;
    }

    private function __construct(private readonly bool $signalWorkers) {}

    public function running(): bool
    {
        $this->poll();
        foreach ($this->procs as $p) {
            if ($p['exit'] !== null) {
                return false;
            }
        }

        return true;
    }

    public function stopped(): bool
    {
        $this->poll();
        foreach ($this->procs as $p) {
            if ($p['exit'] === null) {
                return false;
            }
        }

        return true;
    }

    public function exitCode(): ?int
    {
        $this->poll();
        foreach ($this->procs as $p) {
            if ($p['exit'] !== null) {
                return $p['exit'];
            }
        }

        return null;
    }

    public function listening(BindAddress $address): bool
    {
        $s = @stream_socket_client('tcp://'.$address->connectHost().':'.$address->port, $errno, $err, 0.2);
        if ($s === false) {
            return false;
        }
        fclose($s);

        return true;
    }

    public function terminate(): void
    {
        $this->signal(SIGTERM);
    }

    public function kill(): void
    {
        $this->signal(SIGKILL);
    }

    public function describe(): string
    {
        return 'pid '.implode(', ', array_column($this->procs, 'pid'));
    }

    private function signal(int $signal): void
    {
        $this->poll();
        foreach ($this->procs as $p) {
            if ($p['exit'] === null) {
                foreach ($this->signalWorkers ? self::childrenOf($p['pid']) : [] as $pid) {
                    posix_kill($pid, $signal);
                }
                proc_terminate($p['proc'], $signal);
            }
        }
    }

    /** @return list<int> */
    private static function childrenOf(int $pid): array
    {
        $out = @shell_exec('pgrep -P '.$pid.' 2>/dev/null');

        return array_map('intval', preg_split('/\s+/', trim((string) $out), -1, PREG_SPLIT_NO_EMPTY) ?: []);
    }

    /** Records exit codes; proc_get_status reports a code only once, so keep it. */
    private function poll(): void
    {
        foreach ($this->procs as $i => $p) {
            if ($p['exit'] !== null) {
                continue;
            }
            $st = proc_get_status($p['proc']);
            if (! $st['running']) {
                $code = $st['signaled'] ? 128 + $st['termsig'] : $st['exitcode'];
                $this->procs[$i]['exit'] = $code;
                proc_close($p['proc']);
            }
        }
    }
}
