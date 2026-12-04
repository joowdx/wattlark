<?php

// T040: port of crates/wattlark-server/tests/single_instance.rs (T013): only one server may use a
// data directory (FR-019), plus 006 US1-AS3 (FR-011): a lock held the way the Rust server holds
// it (an exclusive flock on `<data dir>/wattlark.lock`, compat.md §6) makes `wattlark:serve` exit
// 1 and say why.

use App\Console\Commands\Serve\InstanceLock;
use App\Console\Commands\Serve\StartError;

/** A fresh data directory for a server process, inside the test's own. */
function siDir(string $base): string
{
    $dir = $base.'/srv-'.bin2hex(random_bytes(3));
    mkdir($dir, 0700, true);

    return $dir;
}

/**
 * Runs `php artisan wattlark:serve` on `$dir` until it exits (10 s cap).
 *
 * @return array{code: int, stdout: string, stderr: string}
 */
function siRunServe(string $dir, string $bind = '127.0.0.1:0'): array
{
    $out = "$dir/serve.out";
    $err = "$dir/serve.err";
    $env = [
        'PATH' => (string) getenv('PATH'),
        'HOME' => (string) (getenv('HOME') ?: sys_get_temp_dir()),
        'WATTLARK_DB' => "$dir/wattlark.db",
        'WATTLARK_KEY' => "$dir/master.key",
        'WATTLARK_BIND' => $bind,
    ];
    $p = proc_open(
        [PHP_BINARY, base_path('artisan'), 'wattlark:serve'],
        [0 => ['file', '/dev/null', 'r'], 1 => ['file', $out, 'w'], 2 => ['file', $err, 'w']],
        $pipes,
        base_path(),
        $env,
    );
    expect($p)->not->toBeFalse();
    $deadline = microtime(true) + 10;
    do {
        $st = proc_get_status($p);
        if (! $st['running']) {
            break;
        }
        usleep(20_000);
    } while (microtime(true) < $deadline);
    if ($st['running']) {
        proc_terminate($p, 9);
        proc_close($p);
        throw new RuntimeException('wattlark:serve did not exit: '.file_get_contents($err));
    }
    proc_close($p);

    return ['code' => $st['exitcode'], 'stdout' => (string) file_get_contents($out), 'stderr' => (string) file_get_contents($err)];
}

test('second_lock_on_the_same_dir_fails', function () {
    $dir = siDir($this->dataDir);
    $held = InstanceLock::acquire($dir);
    expect(fn () => InstanceLock::acquire($dir))
        ->toThrow(fn (StartError $e) => expect($e->kind)->toBe(StartError::LOCKED));
    unset($held);
});

test('lock_is_released_when_dropped', function () {
    $dir = siDir($this->dataDir);
    $lock = InstanceLock::acquire($dir);
    unset($lock);
    expect(InstanceLock::acquire($dir))->toBeInstanceOf(InstanceLock::class);
});

test('second_server_process_exits_with_an_error', function () {
    $dir = siDir($this->dataDir);
    $held = InstanceLock::acquire($dir);
    $r = siRunServe($dir);
    expect($r['code'])->not->toBe(0)
        ->and($r['stderr'])->toContain('another wattlark server');
    unset($held);
});

test('f006_us1_as3_a_lock_held_by_another_process_stops_serve_with_exit_1', function () {
    $dir = siDir($this->dataDir);
    $lockPath = "$dir/wattlark.lock";
    // Another process holds the lock as the Rust server does: an exclusive flock, never truncated.
    $holder = proc_open(
        [PHP_BINARY, '-r', '$f = fopen($argv[1], "c"); flock($f, LOCK_EX | LOCK_NB) or exit(3); echo "held\n"; fgets(STDIN);', $lockPath],
        [0 => ['pipe', 'r'], 1 => ['pipe', 'w'], 2 => ['file', '/dev/null', 'w']],
        $pipes,
    );
    expect(fgets($pipes[1]))->toBe("held\n");
    // Not in this process: our own flock attempt fails too.
    expect(fn () => InstanceLock::acquire($dir))->toThrow(StartError::class);

    $r = siRunServe($dir);

    expect($r['code'])->toBe(1)
        ->and(trim($r['stderr']))->toBe(
            "wattlark-server: another wattlark server is using $dir (lock $lockPath is held); only one server may poll the plugs",
        )
        // The lock comes before the key: no key was created.
        ->and(file_exists("$dir/master.key"))->toBeFalse();

    fclose($pipes[0]);
    fclose($pipes[1]);
    proc_close($holder);

    // Once the other server is gone the lock is free again.
    expect(InstanceLock::acquire($dir))->toBeInstanceOf(InstanceLock::class);
});
