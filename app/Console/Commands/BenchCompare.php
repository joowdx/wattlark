<?php

namespace App\Console\Commands;

use App\Store\Store;
use Illuminate\Console\Command;
use Illuminate\Database\ConnectionInterface;

/**
 * `wattlark:bench-compare --device= [--hours=1]` (contracts/cli.md, 006 US1-AS2).
 *
 * The new server's first run is the first `server_runs` row of a 0.2 or later version (the Rust
 * server is 0.1.x). Its window is the `--hours` from that run's start. The Rust window is the
 * `--hours` ending with the device's last reading before that start. Both count the distinct
 * seconds with a reading; every second of the new window without one must overlap a gap event of
 * the device.
 */
final class BenchCompare extends Command
{
    /** The first version of the PHP server; every Rust server run is older. */
    private const FIRST_NEW_VERSION = '0.2.0';

    protected $signature = 'wattlark:bench-compare
        {--device= : device id}
        {--hours=1 : hours to compare, a whole number}';

    protected $description = 'Compares one device\'s last Rust hour(s) of readings with the new server\'s first';

    public function handle(Store $store): int
    {
        $device = (string) $this->option('device');
        if (! ctype_digit($device) || (int) $device < 1) {
            return $this->refuse('--device must be a device id');
        }
        $device = (int) $device;
        $hours = (string) $this->option('hours');
        if (! ctype_digit($hours) || (int) $hours < 1) {
            return $this->refuse('--hours must be a whole number of hours, 1 or more');
        }
        $spanS = (int) $hours * 3600;

        $db = $store->reader();
        if ($db->selectOne('SELECT id FROM devices WHERE id = ?', [$device]) === null) {
            return $this->refuse("no device $device");
        }
        $newStartMs = $this->newServerStartMs($db);
        if ($newStartMs === null) {
            return $this->refuse('the new server has not run on this database yet (no server_runs row of version '.self::FIRST_NEW_VERSION.' or later)');
        }
        $lastRust = $db->selectOne('SELECT max(ts_ms) AS m FROM readings WHERE device_id = ? AND ts_ms < ?', [$device, $newStartMs])->m;
        if ($lastRust === null) {
            return $this->refuse("device $device has no readings from the Rust server");
        }

        // Rust: the `$spanS` seconds ending with the second of its last reading.
        $rustTo = intdiv((int) $lastRust, 1000) + 1;
        $rustFrom = $rustTo - $spanS;
        $rust = $this->seconds($db, $device, $rustFrom, $rustTo);
        // New: the `$spanS` seconds from the second the new server started.
        $newFrom = intdiv($newStartMs, 1000);
        $newTo = $newFrom + $spanS;
        $new = $this->seconds($db, $device, $newFrom, $newTo);

        $gaps = $db->select(
            "SELECT started_ms, ended_ms FROM events
              WHERE device_id = ? AND kind = 'gap' AND started_ms < ? AND (ended_ms IS NULL OR ended_ms > ?)",
            [$device, $newTo * 1000, $newFrom * 1000],
        );
        $unexplained = [];
        for ($s = $newFrom; $s < $newTo; $s++) {
            if (! isset($new[$s]) && ! self::inGap($gaps, $s)) {
                $unexplained[] = $s;
            }
        }

        $this->line(sprintf('device %d, %d h', $device, $hours));
        $this->line(sprintf('Rust server: %d of %d s with a reading (%s to %s)', count($rust), $spanS, self::time($rustFrom), self::time($rustTo)));
        $this->line(sprintf('new server: %d of %d s with a reading (%s to %s)', count($new), $spanS, self::time($newFrom), self::time($newTo)));
        $this->line(sprintf('missing outside a gap: %d s', count($unexplained)));
        foreach (self::ranges($unexplained) as [$from, $to]) {
            $this->line($from === $to
                ? '  '.self::time($from)
                : sprintf('  %s to %s (%d s)', self::time($from), self::time($to), $to - $from + 1));
        }

        $pass = count($new) >= count($rust) && $unexplained === [];
        $this->line($pass ? 'PASS' : 'FAIL');

        return $pass ? self::SUCCESS : self::FAILURE;
    }

    private function newServerStartMs(ConnectionInterface $db): ?int
    {
        foreach ($db->select('SELECT started_ms, version FROM server_runs ORDER BY started_ms, id') as $run) {
            if (version_compare((string) $run->version, self::FIRST_NEW_VERSION, '>=')) {
                return (int) $run->started_ms;
            }
        }

        return null;
    }

    /** @return array<int, true> the seconds in [`$from`, `$to`) with a reading of the device */
    private function seconds(ConnectionInterface $db, int $device, int $from, int $to): array
    {
        $rows = $db->select(
            'SELECT DISTINCT ts_ms / 1000 AS s FROM readings WHERE device_id = ? AND ts_ms >= ? AND ts_ms < ?',
            [$device, $from * 1000, $to * 1000],
        );
        $seconds = [];
        foreach ($rows as $row) {
            $seconds[(int) $row->s] = true;
        }

        return $seconds;
    }

    /** @param  list<object{started_ms: int, ended_ms: ?int}>  $gaps */
    private static function inGap(array $gaps, int $second): bool
    {
        foreach ($gaps as $gap) {
            if ($gap->started_ms < ($second + 1) * 1000 && ($gap->ended_ms === null || $gap->ended_ms > $second * 1000)) {
                return true;
            }
        }

        return false;
    }

    /**
     * @param  list<int>  $seconds  ascending
     * @return list<array{0: int, 1: int}> runs of consecutive seconds, inclusive
     */
    private static function ranges(array $seconds): array
    {
        $ranges = [];
        foreach ($seconds as $s) {
            $last = array_key_last($ranges);
            if ($last !== null && $ranges[$last][1] === $s - 1) {
                $ranges[$last][1] = $s;
            } else {
                $ranges[] = [$s, $s];
            }
        }

        return $ranges;
    }

    private static function time(int $second): string
    {
        return gmdate('Y-m-d\TH:i:s\Z', $second);
    }

    private function refuse(string $why): int
    {
        $this->line("bench-compare: $why");

        return self::FAILURE;
    }
}
