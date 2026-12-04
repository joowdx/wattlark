<?php

declare(strict_types=1);

namespace App\Console\Commands;

use Amp\DeferredFuture;
use App\Actions\VerifyAudit;
use App\Console\Commands\Serve\BindAddress;
use App\Console\Commands\Serve\BuiltinServerLauncher;
use App\Console\Commands\Serve\FrankenPhpLauncher;
use App\Console\Commands\Serve\InstanceLock;
use App\Console\Commands\Serve\StartError;
use App\Console\Commands\Serve\WebChild;
use App\Console\Commands\Serve\WebLauncher;
use App\Recorder\Recorder;
use App\Secrets\KeyError;
use App\Secrets\MasterKey;
use App\Store\Store;
use Illuminate\Console\Command;
use Illuminate\Database\QueryException;
use Illuminate\Support\Facades\Log;
use Revolt\EventLoop;
use Symfony\Component\Console\Output\OutputInterface;
use Throwable;

use function Amp\async;
use function Amp\delay;

/**
 * The server (contracts/cli.md `wattlark:serve`, research.md R2 and R11; Rust `main` + `App::build`
 * + `serve`). Takes the instance lock, the master key and the database in the Rust order, verifies
 * the audit chain, runs the recorder on the Revolt loop and supervises the web server child:
 * loopback only until an owner exists, then restarted on WATTLARK_BIND; restarted 1 s after it
 * exits. SIGTERM/SIGINT, or the 512 MB / 7-day planned exit, stop it cleanly with exit 0. A
 * refusal prints `wattlark-server: <why>` on stderr and exits 1.
 */
final class Serve extends Command
{
    protected $signature = 'wattlark:serve';

    protected $description = 'Run the wattlark server: the plug recorder and the web server';

    /** Wait before restarting a web child that exited. */
    public const float CHILD_RESTART_S = 1.0;

    /** How often to look for the first owner while listening on loopback only. */
    public const float OWNER_CHECK_S = 1.0;

    /** SIGTERM grace for the web child before SIGKILL. */
    public const float CHILD_STOP_S = 5.0;

    private const float TICK_S = 0.25;

    private ?InstanceLock $lock = null;

    private ?WebChild $child = null;

    private ?Recorder $recorder = null;

    /** @var array<string, int> last time (hrtime s) each loop error was logged */
    private array $loopErrors = [];

    public function handle(): int
    {
        // An exception escaping a loop callback is logged and the server goes on, as a panicking
        // tokio task does not stop the Rust server (Rust logs the panic).
        $previousHandler = EventLoop::getErrorHandler();
        EventLoop::setErrorHandler(fn (Throwable $e) => $this->loopError($e));
        try {
            return $this->serve();
        } catch (StartError|KeyError $e) {
            return $this->refuse($e->getMessage());
        } catch (Throwable $e) {
            return $this->refuse(self::message($e));
        } finally {
            if ($this->recorder?->started()) {
                try {
                    $this->recorder->shutdown();
                } catch (Throwable) {
                }
            }
            $this->recorder = null;
            if ($this->child !== null && ! $this->child->stopped()) {
                $this->child->kill();
            }
            $this->child = null;
            $this->lock?->release();
            $this->lock = null;
            EventLoop::setErrorHandler($previousHandler);
        }
    }

    private function serve(): int
    {
        self::absolutePathsForChild();
        $bind = BindAddress::parse((string) config('wattlark.bind'));
        $dataDir = self::dataDir((string) config('wattlark.db'));
        if (! is_dir($dataDir) && ! @mkdir($dataDir, 0o777, true) && ! is_dir($dataDir)) {
            throw StartError::dataDir($dataDir, error_get_last()['message'] ?? 'mkdir failed');
        }
        // 1. Lock, before the key and the database are opened (compat.md §6).
        $this->lock = InstanceLock::acquire($dataDir);

        // 2. Key.
        $keyPath = (string) config('wattlark.key');
        [$key, $created] = MasterKey::loadOrCreate($keyPath);
        if ($created) {
            $this->note('info', "created master key {$keyPath}");
        }
        $this->laravel->instance(MasterKey::class, $key);

        // 3. Database and migrate.
        try {
            $store = $this->laravel->make(Store::class);
            $store->reader()->selectOne('SELECT 1');
        } catch (Throwable $e) {
            throw StartError::store(self::message($e), $e);
        }

        // 4. Audit verify (sets the shared `audit_ok` flag the web child reads).
        $v = $this->laravel->make(VerifyAudit::class)->handle();
        if ($v->ok) {
            $this->note('info', "audit chain verified ({$v->entries} entries)");
        } else {
            $this->note('error', "AUDIT CHAIN BROKEN at seq {$v->firstBadSeq}: configuration changes are refused until this is resolved");
        }

        // 5. Owner count.
        $owner = self::hasOwner($store);

        // 6-11. Clock recovery, heartbeat, writer, retention, storage watch, pollers.
        $recorder = $this->recorder = $this->laravel->make(Recorder::class);
        $recorder->start();

        // 12. Web child.
        return $this->runServer($bind, $owner, $store, $recorder);
    }

    private function runServer(BindAddress $bind, bool $owner, Store $store, Recorder $recorder): int
    {
        $launcher = $this->launcher();
        /** @var DeferredFuture<string> $stop */
        $stop = new DeferredFuture;
        $requestStop = static function (string $why) use ($stop): void {
            if (! $stop->isComplete()) {
                $stop->complete($why);
            }
        };
        $signals = [];
        foreach ([SIGINT => 'SIGINT', SIGTERM => 'SIGTERM'] as $signal => $name) {
            $signals[] = EventLoop::onSignal($signal, fn () => $requestStop("{$name} received"));
        }
        $startedNs = hrtime(true);

        $listen = BindAddress::listeners($bind, $owner);
        $this->startChild($launcher, $listen);
        if (! $owner) {
            $this->note('info', 'no owner yet: POST /api/setup from this machine');
        }

        $stopping = false;
        $supervisor = async(function () use (&$stopping, &$owner, &$listen, $bind, $store, $launcher, $startedNs, $requestStop): void {
            $downSince = null;
            $nextOwnerCheck = 0.0;
            while (! $stopping) {
                $now = hrtime(true) / 1e9;
                if ($this->child === null || ! $this->child->running()) {
                    if ($downSince === null) {
                        $downSince = $now;
                        if ($this->child !== null) {
                            $code = $this->child->exitCode();
                            $this->note('warning', 'web server exited (code '.($code ?? '?').'); restarting in 1 s');
                            $this->child->kill();
                        }
                    } elseif ($now - $downSince >= self::CHILD_RESTART_S) {
                        $downSince = null;
                        $this->startChild($launcher, $listen);
                    }
                }
                if (! $owner && $now >= $nextOwnerCheck) {
                    $nextOwnerCheck = $now + self::OWNER_CHECK_S;
                    if ($this->ownerAppeared($store)) {
                        $owner = true;
                        $next = BindAddress::listeners($bind, true);
                        if (self::names($next) !== self::names($listen)) {
                            $this->note('info', 'owner exists: moving the web server to '.implode(' and ', self::names($next)));
                            $listen = $next;
                            if ($this->child?->running()) {
                                $this->stopChild();
                                $this->startChild($launcher, $listen);
                                $downSince = null;
                            }
                        }
                    }
                }
                $planned = $this->plannedExit($startedNs);
                if ($planned !== null) {
                    $requestStop($planned);
                }
                delay(self::TICK_S);
            }
        });

        $why = $stop->getFuture()->await();
        $stopping = true;
        $supervisor->await();
        $this->note('info', "stopping: {$why}");
        // Stop pollers, flush the writer, last heartbeat; then close the child; then the lock.
        $recorder->shutdown();
        $this->stopChild();
        $this->lock?->release();
        $this->lock = null;
        foreach ($signals as $id) {
            EventLoop::cancel($id);
        }
        $this->note('info', 'stopped');

        return self::SUCCESS;
    }

    /** Starts the child and waits (10 s cap) until it answers on every address. */
    private function startChild(WebLauncher $launcher, array $listen): void
    {
        try {
            $this->child = $launcher->start($listen);
        } catch (Throwable $e) {
            $this->child = null;
            $this->note('error', 'cannot start the web server: '.$e->getMessage());

            return;
        }
        $deadline = hrtime(true) + 10_000_000_000;
        foreach ($listen as $address) {
            while (! $this->child->listening($address)) {
                if (! $this->child->running() || hrtime(true) > $deadline) {
                    $this->note('warning', "web server is not listening on {$address}");

                    return;
                }
                delay(0.05);
            }
            $this->note('info', "listening on {$address} ({$this->child->describe()})");
        }
    }

    /** SIGTERM, up to 5 s, then SIGKILL. */
    private function stopChild(): void
    {
        $child = $this->child;
        $this->child = null;
        if ($child === null || $child->stopped()) {
            return;
        }
        $child->terminate();
        $deadline = hrtime(true) + (int) (self::CHILD_STOP_S * 1e9);
        while (! $child->stopped() && hrtime(true) < $deadline) {
            delay(0.05);
        }
        if (! $child->stopped()) {
            $this->note('warning', 'web server did not stop in 5 s; killing it');
            $child->kill();
            $deadline = hrtime(true) + 2_000_000_000;
            while (! $child->stopped() && hrtime(true) < $deadline) {
                delay(0.05);
            }
        }
    }

    private function launcher(): WebLauncher
    {
        if ($this->laravel->bound(WebLauncher::class)) {
            return $this->laravel->make(WebLauncher::class);
        }
        $kind = (string) config('wattlark.serve.launcher', 'auto');
        if ($kind === 'auto') {
            // Inside the static binary PHP_BINARY is the FrankenPHP binary itself.
            $kind = preg_match('/^php(\d[\d.]*)?$/i', basename(PHP_BINARY)) === 1 ? 'builtin' : 'frankenphp';
        }

        return match ($kind) {
            'builtin' => new BuiltinServerLauncher(
                PHP_BINARY,
                public_path(),
                base_path('vendor/laravel/framework/src/Illuminate/Foundation/resources/server.php'),
            ),
            'frankenphp' => new FrankenPhpLauncher(
                PHP_BINARY,
                (string) config('wattlark.serve.caddyfile', base_path('build/Caddyfile.tpl')),
                storage_path('framework/Caddyfile'),
                public_path(),
            ),
            default => throw new \InvalidArgumentException("unknown wattlark.serve.launcher {$kind}"),
        };
    }

    private function plannedExit(int $startedNs): ?string
    {
        $maxMb = (int) config('wattlark.serve.max_memory_mb', 512);
        $memory = memory_get_usage(true);
        if ($maxMb > 0 && $memory > $maxMb * 1_048_576) {
            return sprintf('planned restart: memory %d MB is over %d MB', intdiv($memory, 1_048_576), $maxMb);
        }
        $maxUptime = (int) config('wattlark.serve.max_uptime_s', 7 * 86_400);
        $uptime = intdiv(hrtime(true) - $startedNs, 1_000_000_000);
        if ($maxUptime > 0 && $uptime >= $maxUptime) {
            return sprintf('planned restart: up %d s (limit %d s)', $uptime, $maxUptime);
        }

        return null;
    }

    private function ownerAppeared(Store $store): bool
    {
        try {
            return self::hasOwner($store);
        } catch (Throwable $e) {
            $this->note('warning', 'owner check failed: '.self::message($e));

            return false;
        }
    }

    private static function hasOwner(Store $store): bool
    {
        return (int) $store->reader()->selectOne('SELECT count(*) AS n FROM users')->n > 0;
    }

    /**
     * The web child runs in another directory (public/ or the app root), so a relative or
     * defaulted WATTLARK_DB, WATTLARK_KEY or storage path would name other files there: hand it
     * absolute paths, resolved against this process's working directory.
     */
    private static function absolutePathsForChild(): void
    {
        $paths = [
            'WATTLARK_DB' => (string) config('wattlark.db'),
            'WATTLARK_KEY' => (string) config('wattlark.key'),
            'LARAVEL_STORAGE_PATH' => storage_path(),
        ];
        $db = getenv('DB_DATABASE');
        if (is_string($db) && $db !== '' && $db !== ':memory:') {
            $paths['DB_DATABASE'] = $db;
        }
        foreach ($paths as $name => $value) {
            $abs = str_starts_with($value, '/') ? $value : rtrim((string) getcwd(), '/').'/'.$value;
            putenv("{$name}={$abs}");
            $_ENV[$name] = $abs;
            $_SERVER[$name] = $abs;
        }
    }

    /** Directory holding the database; the lock file lives there (Rust `Config::data_dir`). */
    private static function dataDir(string $db): string
    {
        $dir = dirname($db);

        return $dir === '' ? '.' : $dir;
    }

    /**
     * @param  list<BindAddress>  $listen
     * @return list<string>
     */
    private static function names(array $listen): array
    {
        return array_map('strval', $listen);
    }

    /** A query exception's message carries its bindings: report only the driver's message. */
    private static function message(Throwable $e): string
    {
        if ($e instanceof StartError) {
            return $e->getMessage();
        }
        if ($e instanceof QueryException) {
            return $e->getPrevious()?->getMessage() ?? 'query failed';
        }

        return $e->getMessage();
    }

    /** Logs an error from a loop callback, each distinct one at most once a minute. */
    private function loopError(Throwable $e): void
    {
        $key = $e::class.' '.$e->getFile().':'.$e->getLine();
        $now = intdiv(hrtime(true), 1_000_000_000);
        if (($this->loopErrors[$key] ?? PHP_INT_MIN) > $now - 60) {
            return;
        }
        $this->loopErrors[$key] = $now;
        $this->note('error', 'background task failed: '.self::message($e).' ('.$e->getFile().':'.$e->getLine().')');
    }

    private function refuse(string $why): int
    {
        $this->output->getErrorStyle()->writeln("wattlark-server: {$why}", OutputInterface::OUTPUT_RAW);

        return self::FAILURE;
    }

    /** One log line: to the Laravel log and to stdout (the service manager's log). */
    private function note(string $level, string $message): void
    {
        Log::log($level, $message);
        $this->output->writeln(sprintf('%s %s %s', date('Y-m-d\TH:i:sP'), strtoupper($level), $message), OutputInterface::OUTPUT_RAW);
    }
}
