<?php
// R2 spike (T001): from `frankenphp php-cli`, run `php-server` (classic mode, no --worker)
// as a child process of the same binary, restart it on another address, stream SSE through
// it, and stop it with SIGTERM.
//
// Usage: <frankenphp-binary> php-cli build/spike/child.php
//   PHP_BINARY inside FrankenPHP's php-cli is the frankenphp binary itself.

$bin = PHP_BINARY;
$ok = true;
$check = function (string $what, bool $cond, string $detail = '') use (&$ok): void {
    $ok = $ok && $cond;
    printf("%-4s %s%s\n", $cond ? 'ok' : 'FAIL', $what, $detail === '' ? '' : "  ($detail)");
};

printf("PHP_BINARY=%s\nSAPI=%s PHP=%s cwd=%s\n\n", $bin, PHP_SAPI, PHP_VERSION, getcwd());

function freePort(string $host): int
{
    $s = stream_socket_server("tcp://$host:0", $errno, $err);
    if ($s === false) {
        throw new RuntimeException("$host: $err");
    }
    $port = (int) substr(strrchr(stream_socket_get_name($s, false), ':'), 1);
    fclose($s);
    return $port;
}

function startServer(string $bin, string $listen, ?string $root, string $log)
{
    $cmd = [$bin, 'php-server', '--listen', $listen, '--no-compress'];
    if ($root !== null) {
        array_push($cmd, '--root', $root);
    }
    $p = proc_open($cmd, [0 => ['file', '/dev/null', 'r'], 1 => ['file', $log, 'a'], 2 => ['file', $log, 'a']], $pipes);
    if ($p === false) {
        throw new RuntimeException('proc_open failed');
    }
    return $p;
}

function waitReady(string $hostPort, float $timeout = 15.0): ?float
{
    $t0 = microtime(true);
    while (microtime(true) - $t0 < $timeout) {
        $s = @stream_socket_client("tcp://$hostPort", $e, $m, 0.2);
        if ($s) {
            fclose($s);
            return microtime(true) - $t0;
        }
        usleep(50_000);
    }
    return null;
}

/** Plain HTTP/1.1 GET over a socket (no curl needed). Returns [status, headers, body]. */
function httpGet(string $hostPort, string $path, string $hostHeader = 'localhost'): array
{
    $s = stream_socket_client("tcp://$hostPort", $e, $m, 5);
    fwrite($s, "GET $path HTTP/1.1\r\nHost: $hostHeader\r\nConnection: close\r\n\r\n");
    $raw = stream_get_contents($s);
    fclose($s);
    [$head, $body] = explode("\r\n\r\n", $raw, 2) + [1 => ''];
    preg_match('#^HTTP/\S+ (\d+)#', $head, $m);
    return [(int) ($m[1] ?? 0), $head, $body];
}

/** Stop with SIGTERM and wait. Returns [seconds, exitcode, signaled, termsig]. */
function stopServer($p, float $timeout = 10.0): array
{
    $t0 = microtime(true);
    proc_terminate($p, 15);
    do {
        $st = proc_get_status($p);
        if (!$st['running']) {
            return [microtime(true) - $t0, $st['exitcode'], $st['signaled'], $st['termsig']];
        }
        usleep(20_000);
    } while (microtime(true) - $t0 < $timeout);
    proc_terminate($p, 9);
    return [null, null, null, null];
}

// Document root with a plain page and an SSE endpoint.
$root = sys_get_temp_dir() . '/wattlark-child-spike-' . getmypid();
@mkdir($root);
file_put_contents("$root/index.php", '<?php echo "hello from ", PHP_SAPI, " pid ", getmypid();');
file_put_contents("$root/sse.php", <<<'PHP'
<?php
header('Content-Type: text/event-stream');
header('Cache-Control: no-cache');
while (ob_get_level()) { ob_end_flush(); }
for ($i = 1; $i <= 12; $i++) {           // every 250 ms for 3 s
    echo "event: tick\ndata: {\"i\":$i,\"t\":", sprintf('%.3f', microtime(true)), "}\n\n";
    flush();
    usleep(250_000);
}
PHP);
$log = sys_get_temp_dir() . '/wattlark-child-spike.log';
@unlink($log);

// 1. start on 127.0.0.1:<free port>
$a = '127.0.0.1:' . freePort('127.0.0.1');
$p = startServer($bin, $a, $root, $log);
$ready = waitReady($a);
$check("php-server child listening on $a", $ready !== null, sprintf('ready after %.2f s, pid %d', $ready, proc_get_status($p)['pid']));
[$code, , $body] = httpGet($a, '/');
$check('GET / answers', $code === 200, "$code: $body");

// 2. SSE streams incrementally (arrival times of each event at the client)
$s = stream_socket_client("tcp://$a", $e, $m, 5);
$t0 = microtime(true);
fwrite($s, "GET /sse.php HTTP/1.1\r\nHost: localhost\r\nAccept: text/event-stream\r\nConnection: close\r\n\r\n");
$buf = '';
$arrivals = [];
while (!feof($s)) {
    $chunk = fread($s, 8192);
    if ($chunk === '' || $chunk === false) {
        continue;
    }
    $before = substr_count($buf, "\n\n");
    $buf .= $chunk;
    for ($n = substr_count($buf, "\n\n") - $before; $n > 0; $n--) {
        $arrivals[] = microtime(true) - $t0;
    }
}
fclose($s);
$events = $arrivals;                   // headers end in \r\n\r\n, so every \n\n is one event
$ctype = preg_match('#content-type: ([^\r\n]+)#i', $buf, $m) ? $m[1] : '?';
$gaps = [];
for ($i = 1; $i < count($events); $i++) {
    $gaps[] = $events[$i] - $events[$i - 1];
}
$check('SSE content-type', str_starts_with($ctype, 'text/event-stream'), $ctype);
$check(
    'SSE arrives incrementally',
    count($events) === 12 && $events[0] < 0.5 && min($gaps) > 0.15 && end($events) > 2.5,
    sprintf('%d events, first %.3f s, last %.3f s, gaps %.3f..%.3f s', count($events), $events[0] ?? -1, end($events), min($gaps ?: [0]), max($gaps ?: [0]))
);

// 3. restart on a different address: stop, then start on [::1]:<other port>
[$secs, $exit, $sig, $termsig] = stopServer($p);
$check('SIGTERM stop (before restart)', $secs !== null, sprintf('%.2f s, exit %s, signaled %s', $secs, var_export($exit, true), var_export($sig, true)));
$b = '[::1]:' . freePort('[::1]');
$p = startServer($bin, $b, $root, $log);
$ready = waitReady($b);
$check("restarted on $b", $ready !== null, sprintf('ready after %.2f s', $ready));
[$code, , $body] = httpGet($b, '/');
$check('GET / on new address', $code === 200, "$code: $body");
$oldGone = @stream_socket_client("tcp://$a", $e, $m, 0.5) === false;
$check("old address $a closed", $oldGone);

// 4. clean stop with SIGTERM
[$secs, $exit, $sig, $termsig] = stopServer($p);
$check('SIGTERM stop', $secs !== null, sprintf('%.2f s, exit %s, signaled %s, termsig %s', $secs, var_export($exit, true), var_export($sig, true), var_export($termsig, true)));
$check("address $b closed", @stream_socket_client("tcp://$b", $e, $m, 0.5) === false);

// 5. the embedded app (when the binary has one): php-server with no --root serves it
$c = '127.0.0.1:' . freePort('127.0.0.1');
$p = startServer($bin, $c, null, $log);
if (waitReady($c) !== null) {
    [$code, $head, $body] = httpGet($c, '/');
    $isLaravel = stripos($body, 'laravel') !== false;
    printf("info GET / with no --root on %s -> %d, %d bytes%s\n", $c, $code, strlen($body), $isLaravel ? ', Laravel welcome page' : '');
    stopServer($p);
}

array_map('unlink', glob("$root/*"));
rmdir($root);
echo "\nchild log: $log\n", $ok ? "PASS\n" : "FAIL\n";
exit($ok ? 0 : 1);
