<?php

// T041: port of crates/wattlark-server/tests/serve_bind.rs. `wattlark:serve` keeps serving after
// setup, whether WATTLARK_BIND is the loopback address itself or a wildcard on the same port, and
// keeps serving when started with an owner already set up (R11, compat.md §6).
//
// The three ported tests run the real command as a child process; its web child is PHP's built-in
// server (the `builtin` launcher `php artisan wattlark:serve` picks when PHP_BINARY is not
// FrankenPHP). Rust checks `GET /login`; the owner screens are not built yet (US2), so these check
// `GET /api/health`, which every listener serves without a session.
//
// The rest run the command in this process with a fake web child (T058).

use App\Console\Commands\Serve\BindAddress;
use App\Console\Commands\Serve\InstanceLock;
use App\Console\Commands\Serve\StartError;
use App\Console\Commands\Serve\WebChild;
use App\Console\Commands\Serve\WebLauncher;
use Illuminate\Support\Facades\Artisan;
use Revolt\EventLoop;
use Symfony\Component\Console\Output\BufferedOutput;
use Tests\Support\Constants;

/** `wattlark:serve` as a child process on its own data directory. */
final class SbServer
{
    /** @var resource */
    private $proc;

    public readonly string $out;

    public function __construct(public readonly string $dir, string $bind)
    {
        $this->out = "$dir/serve.out";
        $env = [
            'PATH' => (string) getenv('PATH'),
            'HOME' => (string) (getenv('HOME') ?: sys_get_temp_dir()),
            'WATTLARK_DB' => "$dir/wattlark.db",
            'WATTLARK_KEY' => "$dir/master.key",
            'WATTLARK_BIND' => $bind,
        ];
        $proc = proc_open(
            [PHP_BINARY, base_path('artisan'), 'wattlark:serve'],
            [0 => ['file', '/dev/null', 'r'], 1 => ['file', $this->out, 'a'], 2 => ['file', "$dir/serve.err", 'a']],
            $pipes,
            base_path(),
            $env,
        );
        if ($proc === false) {
            throw new RuntimeException('cannot start wattlark:serve');
        }
        $this->proc = $proc;
    }

    public function running(): bool
    {
        return proc_get_status($this->proc)['running'];
    }

    /** Waits (10 s cap) until the server's log has a line containing `$text`. */
    public function waitForLog(string $text): void
    {
        $deadline = microtime(true) + 10;
        while (! str_contains((string) @file_get_contents($this->out), $text)) {
            if (microtime(true) > $deadline || ! $this->running()) {
                throw new RuntimeException("no \"$text\" in the log:\n".@file_get_contents($this->out).@file_get_contents("$this->dir/serve.err"));
            }
            usleep(20_000);
        }
    }

    /** SIGTERM, then the exit code (10 s cap). */
    public function stop(): int
    {
        proc_terminate($this->proc, SIGTERM);
        $deadline = microtime(true) + 10;
        while (($st = proc_get_status($this->proc))['running']) {
            if (microtime(true) > $deadline) {
                proc_terminate($this->proc, SIGKILL);
                proc_close($this->proc);
                throw new RuntimeException('wattlark:serve did not stop on SIGTERM');
            }
            usleep(20_000);
        }
        proc_close($this->proc);

        return $st['exitcode'];
    }

    public function __destruct()
    {
        if (is_resource($this->proc) && proc_get_status($this->proc)['running']) {
            proc_terminate($this->proc, SIGKILL);
        }
    }
}

/** Plain HTTP/1.1 to 127.0.0.1:`$port`; returns the raw response. */
function sbHttp(int $port, string $method, string $path, string $body = ''): string
{
    $s = @stream_socket_client("tcp://127.0.0.1:$port", $errno, $err, 5);
    if ($s === false) {
        return "connect failed: $err";
    }
    fwrite($s, "$method $path HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n"
        .'Content-Length: '.strlen($body)."\r\nConnection: close\r\n\r\n$body");
    stream_set_timeout($s, 10);
    $out = (string) stream_get_contents($s);
    fclose($s);

    return $out;
}

function sbFreePort(): int
{
    $s = stream_socket_server('tcp://127.0.0.1:0');
    $port = (int) substr(strrchr((string) stream_socket_get_name($s, false), ':'), 1);
    fclose($s);

    return $port;
}

function sbSetupOwner(int $port): void
{
    $body = json_encode(['login' => Constants::OWNER_LOGIN, 'password' => Constants::OWNER_PASSWORD]);
    $r = sbHttp($port, 'POST', '/api/setup', $body);
    expect($r)->toStartWith('HTTP/1.1 201');
}

function sbAssertStillServing(SbServer $server, int $port): void
{
    usleep(200_000);
    expect($server->running())->toBeTrue('serve exited');
    expect(sbHttp($port, 'GET', '/api/health'))->toStartWith('HTTP/1.1 200');
}

function sbStart(string $dir, string $bind, int $port): SbServer
{
    $server = new SbServer($dir, $bind);
    $server->waitForLog("listening on 127.0.0.1:$port (");

    return $server;
}

function sbDir(string $base): string
{
    $dir = $base.'/srv-'.bin2hex(random_bytes(3));
    mkdir($dir, 0700, true);

    return $dir;
}

test('loopback_bind_keeps_serving_after_setup', function () {
    $port = sbFreePort();
    $server = sbStart(sbDir($this->dataDir), "127.0.0.1:$port", $port);
    sbSetupOwner($port);
    sbAssertStillServing($server, $port);
    expect($server->stop())->toBe(0);
});

test('wildcard_bind_keeps_serving_after_setup', function () {
    $port = sbFreePort();
    $server = sbStart(sbDir($this->dataDir), "0.0.0.0:$port", $port);
    sbSetupOwner($port);
    // The owner check (every second) restarts the web child on the wildcard address.
    $server->waitForLog("listening on 0.0.0.0:$port (");
    sbAssertStillServing($server, $port);
    expect($server->stop())->toBe(0);
});

test('wildcard_bind_keeps_serving_when_owner_exists', function () {
    $dir = sbDir($this->dataDir);
    $port = sbFreePort();
    $first = sbStart($dir, "127.0.0.1:$port", $port);
    sbSetupOwner($port);
    expect($first->stop())->toBe(0);

    $server = new SbServer($dir, "0.0.0.0:$port");
    $server->waitForLog("listening on 0.0.0.0:$port (");
    sbAssertStillServing($server, $port);
    // The stop is recorded: the last run's heartbeat is written at shutdown.
    expect($server->stop())->toBe(0)
        ->and(file_get_contents($server->out))->toContain('stopped');
});

// ---- T058: the command in this process, with a fake web child ----

final class SbFakeChild implements WebChild
{
    public bool $alive = true;

    public bool $terminated = false;

    public function running(): bool
    {
        return $this->alive;
    }

    public function stopped(): bool
    {
        return ! $this->alive;
    }

    public function exitCode(): ?int
    {
        return $this->alive ? null : 9;
    }

    public function listening(BindAddress $address): bool
    {
        return $this->alive;
    }

    public function terminate(): void
    {
        $this->terminated = true;
        $this->alive = false;
    }

    public function kill(): void
    {
        $this->alive = false;
    }

    public function describe(): string
    {
        return 'fake';
    }
}

final class SbFakeLauncher implements WebLauncher
{
    /** @var list<list<string>> */
    public array $starts = [];

    /** @var list<SbFakeChild> */
    public array $children = [];

    public function start(array $listen): WebChild
    {
        $this->starts[] = array_map(fn (BindAddress $a) => (string) $a, $listen);

        return $this->children[] = new SbFakeChild;
    }
}

/**
 * Runs `wattlark:serve` here with a fake child; it ends at the uptime limit.
 *
 * @return array{0: int, 1: string} exit code and output
 */
function sbServeInProcess(object $t, SbFakeLauncher $launcher, int $uptimeS, string $bind = '0.0.0.0:8720'): array
{
    $t->bindRecorderFakes();
    app()->instance(WebLauncher::class, $launcher);
    config(['wattlark.bind' => $bind, 'wattlark.serve.max_uptime_s' => $uptimeS]);
    // Our own buffer: Artisan::output() is the last nested call's (the store's `migrate`).
    $out = new BufferedOutput;
    $code = Artisan::call('wattlark:serve', [], $out);

    return [$code, $out->fetch()];
}

test('serve_listens_on_loopback_until_an_owner_exists_then_on_the_wildcard_bind', function () {
    $launcher = new SbFakeLauncher;
    EventLoop::delay(0.3, function (): void {
        $this->setupOwner()->assertStatus(201);
    });

    [$code, $output] = sbServeInProcess($this, $launcher, 3);

    expect($code)->toBe(0, $output)
        ->and($launcher->starts)->toBe([['127.0.0.1:8720'], ['0.0.0.0:8720']], $output)
        ->and($launcher->children[0]->terminated)->toBeTrue()
        ->and($launcher->children[1]->terminated)->toBeTrue()
        ->and($output)->toContain('planned restart');
});

test('serve_restarts_the_web_child_after_it_exits', function () {
    $launcher = new SbFakeLauncher;
    EventLoop::delay(0.3, function () use ($launcher): void {
        $launcher->children[0]->alive = false;
    });

    [$code, $output] = sbServeInProcess($this, $launcher, 3, '127.0.0.1:8720');

    expect($code)->toBe(0, $output)
        ->and($launcher->starts)->toBe([['127.0.0.1:8720'], ['127.0.0.1:8720']], $output)
        ->and($output)->toContain('web server exited');
});

test('serve_stops_cleanly_on_sigterm', function () {
    $launcher = new SbFakeLauncher;
    EventLoop::delay(0.5, function (): void {
        posix_kill(getmypid(), SIGTERM);
    });

    [$code, $output] = sbServeInProcess($this, $launcher, 60);

    $run = $this->recStore()->reader()->selectOne('SELECT started_ms, heartbeat_ms FROM server_runs ORDER BY id DESC LIMIT 1');
    expect($code)->toBe(0, $output)
        ->and($launcher->children[0]->terminated)->toBeTrue()
        ->and($run)->not->toBeNull()
        ->and($output)->toContain('stopping: SIGTERM received')
        // the lock is released
        ->and(InstanceLock::acquire(dirname((string) config('wattlark.db'))))->toBeObject();
});

test('serve_refuses_a_bind_that_is_not_host_port', function () {
    $launcher = new SbFakeLauncher;
    [$code, $output] = sbServeInProcess($this, $launcher, 60, 'localhost');

    expect($code)->toBe(1)
        ->and($output)->toContain('wattlark-server: WATTLARK_BIND is not a socket address: "localhost"')
        ->and($launcher->starts)->toBe([]);
});

test('listeners_follow_the_owner_and_the_bind', function (string $bind, bool $owner, array $want) {
    expect(array_map('strval', BindAddress::listeners(BindAddress::parse($bind), $owner)))->toBe($want);
})->with([
    ['0.0.0.0:8720', false, ['127.0.0.1:8720']],
    ['0.0.0.0:8720', true, ['0.0.0.0:8720']],
    ['[::]:8720', true, ['[::]:8720']],
    ['127.0.0.1:9000', true, ['127.0.0.1:9000']],
    ['192.168.1.5:8720', false, ['127.0.0.1:8720']],
    ['192.168.1.5:8720', true, ['127.0.0.1:8720', '192.168.1.5:8720']],
    ['[fe80::1]:8720', true, ['127.0.0.1:8720', '[fe80::1]:8720']],
]);

test('bind_addresses_must_be_ip_and_port', function (string $bad) {
    expect(fn () => BindAddress::parse($bad))->toThrow(StartError::class, 'WATTLARK_BIND is not a socket address: "'.$bad.'"');
})->with(['localhost', 'localhost:8720', '0.0.0.0', '0.0.0.0:99999', '::1:8720', '1.2.3:80', '']);
