<?php

declare(strict_types=1);

namespace App\Console\Commands;

use App\Actions\DiskFreeSpace;
use App\Actions\FreeSpace;
use App\Audit\Chain;
use App\Clock\Clock;
use App\Console\Commands\Serve\InstanceLock;
use App\Console\Commands\Serve\StartError;
use App\Import\Copier;
use App\Import\TableChecksum;
use App\Import\VacuumInto;
use App\Secrets\DecryptError;
use App\Secrets\KeyError;
use App\Secrets\MasterKey;
use App\Secrets\Sealer;
use Illuminate\Console\Command;
use PDO;
use Pdo\Sqlite;
use RuntimeException;
use Symfony\Component\Console\Output\OutputInterface;
use Throwable;

/**
 * `wattlark:import {source} [--target=]` (contracts/cli.md, research.md R9, data-model.md
 * Migration run). Copies a Rust-server database into the new server's store:
 *
 * 1. Refuses when the target exists (4), the source's data dir lock is held (2), or the target's
 *    filesystem has less than twice the source size free (5).
 * 2. Opens the source read-only and verifies its audit chain (3).
 * 3. Decrypts every sealed vendor password with WATTLARK_KEY (6); nothing is printed or kept.
 * 4. Checksums every table, then `VACUUM INTO` a temp file next to the target.
 * 5. Adds Laravel's `migrations` table with the baseline row, so `migrate` runs nothing on it.
 * 6. Re-verifies the chain on the copy and compares every table's count and checksum (7).
 * 7. Renames the copy into place.
 *
 * Every run writes `import-<YYYYMMDDTHHMMSSZ>.json` next to the target. Any refusal or failure
 * removes the temp copy; the source file is only ever opened read-only.
 */
final class Import extends Command
{
    public const int LOCK_HELD = 2;

    public const int CHAIN_BROKEN = 3;

    public const int TARGET_EXISTS = 4;

    public const int DISK_SPACE = 5;

    public const int KEY_MISMATCH = 6;

    public const int MISMATCH = 7;

    /** The Laravel migration whose schema a Rust database already holds (research.md R9). */
    public const string BASELINE = '0001_01_01_000000_baseline';

    protected $signature = 'wattlark:import
        {source : the Rust server\'s database}
        {--target= : the new database (default WATTLARK_DB); must not exist}';

    protected $description = 'Copies a Rust-server database into the new server\'s store, verified, leaving the source untouched';

    /** @var array<string, mixed> the Migration run report */
    private array $report = [];

    private ?string $tmp = null;

    /** @var list<InstanceLock> */
    private array $locks = [];

    public function handle(Clock $clock): int
    {
        $source = (string) $this->argument('source');
        $target = self::absolute((string) ($this->option('target') ?: config('wattlark.db')));
        $sourceReal = realpath($source);
        if ($sourceReal === false || ! is_file($sourceReal)) {
            return $this->fail1("source {$source} is not a file");
        }
        $targetDir = dirname($target);
        if (! is_dir($targetDir) && ! @mkdir($targetDir, 0o700, true) && ! is_dir($targetDir)) {
            return $this->fail1("cannot create {$targetDir}");
        }
        if (realpath($target) === $sourceReal) {
            return $this->fail1('the target is the source');
        }

        $this->report = [
            'source' => $sourceReal,
            'target' => $target,
            'started_ms' => $clock->wallMs(),
            'finished_ms' => null,
            'chain_before' => null,
            'chain_after' => null,
            'tables' => [],
            'result' => null,
        ];

        try {
            return $this->import($clock, $sourceReal, $target);
        } finally {
            if ($this->tmp !== null) {
                self::removeDb($this->tmp);
            }
            foreach ($this->locks as $lock) {
                $lock->release();
            }
            $this->locks = [];
        }
    }

    private function import(Clock $clock, string $source, string $target): int
    {
        // 1. Refusals that need no database.
        if (self::dbExists($target)) {
            return $this->refuse($clock, self::TARGET_EXISTS, 'target_exists', 'target exists; pass --target= or move it');
        }
        $sourceDir = dirname($source);
        $targetDir = dirname($target);
        try {
            $this->locks[] = InstanceLock::acquire($sourceDir);
        } catch (StartError $e) {
            if ($e->kind !== StartError::LOCKED) {
                return $this->fail1($e->getMessage());
            }

            return $this->refuse($clock, self::LOCK_HELD, 'lock_held',
                "a server is using {$sourceDir} (lock {$sourceDir}/wattlark.lock is held): stop the old server first");
        }
        if (realpath($targetDir) !== realpath($sourceDir)) {
            try {
                $this->locks[] = InstanceLock::acquire($targetDir);
            } catch (StartError $e) {
                if ($e->kind !== StartError::LOCKED) {
                    return $this->fail1($e->getMessage());
                }

                return $this->refuse($clock, self::LOCK_HELD, 'lock_held',
                    "a server is using {$targetDir} (lock {$targetDir}/wattlark.lock is held): stop it first");
            }
        }
        $size = self::dbSize($source);
        $free = $this->freeSpace($targetDir)->freeBytes();
        if ($free === null || $free < 2 * $size) {
            $needMb = (int) ceil(2 * $size / 1_048_576);
            $freeMb = $free === null ? 'unknown' : (string) intdiv($free, 1_048_576);

            return $this->refuse($clock, self::DISK_SPACE, 'disk_space',
                "not enough free space in {$targetDir}: need {$needMb} MB, {$freeMb} MB free");
        }

        // 2. The source, read-only, and its chain.
        try {
            $src = self::open($source, readOnly: true);
            if (! in_array('audit_log', TableChecksum::tables($src), true)) {
                return $this->fail1("{$source} is not a wattlark database (no audit_log)");
            }
            $before = self::verify($src);
        } catch (\PDOException $e) {
            return $this->fail1("cannot read {$source}: {$e->getMessage()}");
        }
        $this->report['chain_before'] = $before;
        if (! $before['ok']) {
            return $this->refuse($clock, self::CHAIN_BROKEN, 'chain_broken',
                "audit chain breaks at seq {$before['first_bad_seq']}; nothing written");
        }

        // 3. Every sealed vendor password must open with WATTLARK_KEY.
        $why = $this->keyMismatch($src);
        if ($why !== null) {
            return $this->refuse($clock, self::KEY_MISMATCH, 'key_mismatch', "{$why}; nothing written");
        }

        // 4. Checksum, then copy.
        $tables = [];
        foreach (TableChecksum::tables($src) as $table) {
            $tables[$table] = [
                'rows_source' => TableChecksum::count($src, $table),
                'rows_target' => null,
                'sha256_source' => TableChecksum::of($src, $table),
                'sha256_target' => null,
            ];
        }
        $this->tmp = $target.'.import-'.bin2hex(random_bytes(4));
        $old = umask(0o077);
        try {
            $this->copier()->copy($src, $this->tmp);
        } catch (Throwable $e) {
            return $this->fail1('copy failed: '.$e->getMessage());
        } finally {
            umask($old);
        }
        $src = null;
        @chmod($this->tmp, 0o600);

        // 5. Laravel's migrations table with the baseline row.
        $tmp = self::open($this->tmp, readOnly: false);
        $tmp->exec('CREATE TABLE "migrations" ("id" integer primary key autoincrement not null, "migration" varchar not null, "batch" integer not null)');
        $tmp->prepare('INSERT INTO "migrations" ("migration", "batch") VALUES (?, 1)')->execute([self::BASELINE]);
        $tmp = null;

        // 6. Verify the copy.
        $copy = self::open($this->tmp, readOnly: true);
        $after = self::verify($copy);
        $this->report['chain_after'] = $after;
        $problems = [];
        if (! $after['ok']) {
            $problems[] = "audit chain breaks at seq {$after['first_bad_seq']} after copy";
        } elseif ($after['length'] !== $before['length']) {
            $problems[] = "audit chain has {$after['length']} entries after copy, {$before['length']} before";
        }
        $copied = TableChecksum::tables($copy);
        foreach (array_diff($copied, array_keys($tables)) as $extra) {
            $problems[] = "table {$extra} appeared in the copy";
        }
        foreach ($tables as $table => &$row) {
            if (! in_array($table, $copied, true)) {
                $problems[] = "table {$table} is missing from the copy";

                continue;
            }
            $row['rows_target'] = TableChecksum::count($copy, $table);
            $row['sha256_target'] = TableChecksum::of($copy, $table);
            if ($row['rows_target'] !== $row['rows_source']) {
                $problems[] = "table {$table}: {$row['rows_source']} rows in the source, {$row['rows_target']} in the copy";
            } elseif ($row['sha256_target'] !== $row['sha256_source']) {
                $problems[] = "table {$table}: checksum differs";
            }
        }
        unset($row);
        $copy = null;
        $this->report['tables'] = $tables;
        if ($problems !== []) {
            return $this->refuse($clock, self::MISMATCH, 'mismatch',
                implode('; ', $problems).'; temp copy removed, nothing written');
        }

        // 7. Into place.
        if (self::dbExists($target)) {
            return $this->refuse($clock, self::TARGET_EXISTS, 'target_exists', 'target exists; pass --target= or move it');
        }
        if (! @rename($this->tmp, $target)) {
            return $this->fail1("cannot move the copy to {$target}: ".(error_get_last()['message'] ?? 'rename failed'));
        }
        $this->tmp = null;

        $this->report['result'] = 'ok';
        $report = $this->writeReport($clock);
        $width = max(array_map('strlen', array_keys($tables)));
        foreach ($tables as $table => $row) {
            $this->line(sprintf('%-'.$width.'s %9d rows  sha256 %s', $table, $row['rows_target'], $row['sha256_target']));
        }
        $this->line("audit chain: {$before['length']} entries before, {$after['length']} after, verified");
        $this->line("imported {$source} into {$target}");
        $this->line("report: {$report}");

        return self::SUCCESS;
    }

    /** Null when every vendor password decrypts; otherwise why not (never the password or key). */
    private function keyMismatch(Sqlite $src): ?string
    {
        $path = (string) config('wattlark.key');
        if (! file_exists($path)) {
            return "master key does not match: {$path} does not exist";
        }
        try {
            [$key] = MasterKey::loadOrCreate($path);
        } catch (KeyError $e) {
            return 'master key does not match: '.$e->getMessage();
        }
        $sealer = new Sealer($key);
        $rows = $src->query('SELECT id, password_ct, password_nonce FROM vendor_accounts ORDER BY id');
        while (($r = $rows->fetch(PDO::FETCH_ASSOC)) !== false) {
            try {
                $sealer->decrypt((int) $r['id'], (string) $r['password_ct'], (string) $r['password_nonce']);
            } catch (DecryptError) {
                return "master key does not match: vendor account {$r['id']} cannot be decrypted with {$path}";
            }
        }

        return null;
    }

    /** @return array{ok: bool, length: int, first_bad_seq: ?int} */
    private static function verify(Sqlite $db): array
    {
        $rows = $db->query('SELECT * FROM audit_log ORDER BY seq', PDO::FETCH_ASSOC);
        $v = Chain::verify((static function () use ($rows): \Generator {
            foreach ($rows as $r) {
                yield Chain::fromRow($r);
            }
        })());
        $length = $v->ok
            ? (int) $v->entries
            : TableChecksum::count($db, 'audit_log');

        return ['ok' => $v->ok, 'length' => $length, 'first_bad_seq' => $v->firstBadSeq];
    }

    private function refuse(Clock $clock, int $code, string $reason, string $why): int
    {
        $this->report['result'] = "refused:{$reason}";
        $this->writeReport($clock);
        $this->output->getErrorStyle()->writeln("wattlark-import: {$why}", OutputInterface::OUTPUT_RAW);

        return $code;
    }

    /** An error outside the contract's refusals (unreadable source, I/O): exit 1, no report. */
    private function fail1(string $why): int
    {
        $this->output->getErrorStyle()->writeln("wattlark-import: {$why}", OutputInterface::OUTPUT_RAW);

        return self::FAILURE;
    }

    private function writeReport(Clock $clock): string
    {
        $this->report['finished_ms'] = $clock->wallMs();
        $report = $this->report;
        $report['tables'] = (object) $report['tables'];
        $dir = dirname((string) $report['target']);
        $stamp = gmdate('Ymd\THis\Z', intdiv((int) $report['started_ms'], 1000));
        $path = "{$dir}/import-{$stamp}.json";
        for ($i = 2; file_exists($path); $i++) {
            $path = "{$dir}/import-{$stamp}-{$i}.json";
        }
        $json = json_encode($report, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
        if (@file_put_contents($path, $json."\n", LOCK_EX) === false) {
            throw new RuntimeException("cannot write the import report {$path}");
        }

        return $path;
    }

    /** The data dir's free space seam when the target is in it (tests fake it), else the disk's. */
    private function freeSpace(string $targetDir): FreeSpace
    {
        $db = (string) config('wattlark.db');
        if ($db !== '' && realpath(dirname(self::absolute($db))) === realpath($targetDir)) {
            return $this->laravel->make(FreeSpace::class);
        }

        return new DiskFreeSpace($targetDir);
    }

    private function copier(): Copier
    {
        return $this->laravel->bound(Copier::class) ? $this->laravel->make(Copier::class) : new VacuumInto;
    }

    private static function open(string $path, bool $readOnly): Sqlite
    {
        $db = new Sqlite('sqlite:'.$path, null, null, [
            Sqlite::ATTR_OPEN_FLAGS => $readOnly ? Sqlite::OPEN_READONLY : Sqlite::OPEN_READWRITE,
            PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
        ]);
        $db->exec('PRAGMA busy_timeout = 5000');

        return $db;
    }

    /** The database file, or a journal left beside it, is there. */
    private static function dbExists(string $path): bool
    {
        clearstatcache();

        return file_exists($path) || file_exists("{$path}-wal") || file_exists("{$path}-journal");
    }

    /** The source and an unmerged write-ahead log: what a copy may need. */
    private static function dbSize(string $path): int
    {
        clearstatcache();

        return (int) filesize($path) + (is_file("{$path}-wal") ? (int) filesize("{$path}-wal") : 0);
    }

    private static function removeDb(string $path): void
    {
        foreach (['', '-journal', '-wal', '-shm'] as $suffix) {
            if (file_exists($path.$suffix)) {
                @unlink($path.$suffix);
            }
        }
    }

    private static function absolute(string $path): string
    {
        return str_starts_with($path, '/') ? $path : rtrim((string) getcwd(), '/').'/'.$path;
    }
}
