<?php
// R12 spike (T002): on macOS, uptime including sleep = now - sysctl kern.boottime.
// Compares it with CLOCK_MONOTONIC (counts sleep) and CLOCK_UPTIME_RAW (does not)
// from clocks.c, and with PHP hrtime(). Never sleeps the machine.
// Usage: php boottime.php            (any PHP, including `frankenphp php-cli`)

if (PHP_OS_FAMILY !== 'Darwin') {
    fwrite(STDERR, "macOS only (Linux reads /proc/uptime)\n");
    exit(2);
}

/** kern.boottime as float seconds since the epoch. */
function kernBoottime(): float
{
    $out = shell_exec('/usr/sbin/sysctl -n kern.boottime');
    if (!preg_match('/sec = (\d+), usec = (\d+)/', (string) $out, $m)) {
        throw new RuntimeException("cannot parse kern.boottime: $out");
    }
    return (int) $m[1] + (int) $m[2] / 1e6;
}

/** What R12's Clock::bootMs() would compute. */
function bootMs(): int
{
    return (int) round((microtime(true) - kernBoottime()) * 1000);
}

function sysctlTime(string $name): ?float
{
    $out = (string) shell_exec('/usr/sbin/sysctl -n ' . escapeshellarg($name) . ' 2>/dev/null');
    return preg_match('/sec = (\d+), usec = (\d+)/', $out, $m) ? (int) $m[1] + (int) $m[2] / 1e6 : null;
}

// Build the C helper next to the temp dir (needs Xcode CLT `cc`).
$bin = sys_get_temp_dir() . '/wattlark-clocks';
$src = __DIR__ . '/clocks.c';
if (!is_executable($bin) || filemtime($bin) < filemtime($src)) {
    exec('cc -O2 -o ' . escapeshellarg($bin) . ' ' . escapeshellarg($src), $o, $rc);
    if ($rc !== 0) {
        fwrite(STDERR, "cc failed\n");
        exit(2);
    }
}

$boot = kernBoottime();
$hr0 = hrtime(true) / 1e9;
[$rt, $mono, $raw, $up] = array_map('floatval', explode(' ', trim((string) shell_exec(escapeshellarg($bin)))));
$hr1 = hrtime(true) / 1e9;
$hr = ($hr0 + $hr1) / 2;
$bootMs = bootMs();                    // read right after the C sample (pmset below is slow)

$a = $rt - $boot;                      // (a) now - kern.boottime, using the C program's "now"
$slept = $mono - $up;                  // total time asleep since boot
$sleep = sysctlTime('kern.sleeptime');
$wake = sysctlTime('kern.waketime');
$sleepCount = (int) trim((string) shell_exec("/usr/bin/pmset -g log 2>/dev/null | grep -c ' Sleep '"));

printf("kern.boottime          %s\n", date('c', (int) $boot));
printf("kern.sleeptime/waketime %s / %s  (slept since boot: %s)\n",
    $sleep ? date('c', (int) $sleep) : '-', $wake ? date('c', (int) $wake) : '-',
    ($sleep && $sleep > $boot) ? 'yes' : 'no');
printf("pmset -g log ' Sleep ' lines: %d\n\n", $sleepCount);
printf("(a) now - kern.boottime    %14.3f s\n", $a);
printf("(b) CLOCK_MONOTONIC        %14.3f s   diff vs (a) %+.3f s\n", $mono, $a - $mono);
printf("    CLOCK_MONOTONIC_RAW    %14.3f s\n", $raw);
printf("    CLOCK_UPTIME_RAW       %14.3f s   (a) - this = %.3f s\n", $up, $a - $up);
printf("(c) PHP hrtime()           %14.3f s   diff vs UPTIME_RAW %+.3f s\n", $hr, $hr - $up);
printf("slept since boot (MONOTONIC - UPTIME_RAW) %.3f s = %.2f h\n", $slept, $slept / 3600);
printf("bootMs() (R12 formula)     %14d ms  diff vs MONOTONIC %+.3f s\n\n", $bootMs, $bootMs / 1000 - $mono);

$pass = abs($a - $mono) < 1.0 && abs(($a - $up) - $slept) < 1.0 && $slept > 1.0;
echo $pass ? "PASS" : "FAIL", ": (a) matches CLOCK_MONOTONIC within 1 s and exceeds UPTIME_RAW by the slept time",
    $slept > 1.0 ? "\n" : " (machine has not slept since boot, inconclusive)\n";
exit($pass ? 0 : 1);
