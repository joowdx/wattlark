<?php

declare(strict_types=1);

namespace App\Store;

use Closure;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Database\QueryException;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;
use RuntimeException;
use Throwable;

/**
 * Port of `store/mod.rs`: the SQLite repository. The connection settings (WAL, synchronous
 * NORMAL, foreign keys, busy timeout 5 s, `BEGIN IMMEDIATE` transactions) live in
 * config/database.php. Rust keeps a one-connection write pool and a read-only pool; PHP serves
 * one request (or one recorder fiber) at a time on one PDO handle, so `writer()` and `reader()`
 * are the same connection and SQLite's IMMEDIATE lock serialises writers across processes.
 *
 * The query classes (Shops, Machines, Accounts, Devices, Events, Readings, Audit) take the
 * connection as their first argument, as the Rust functions take `&mut SqliteConnection` or
 * `&SqlitePool`. Run a write and its audit entry in one `transaction()`.
 */
final class Store
{
    private function __construct(private readonly ConnectionInterface $db) {}

    /** Opens (creating if needed) the database and runs migrations. */
    public static function open(?string $connection = null): self
    {
        $name = $connection ?? (string) config('database.default');
        $path = (string) config("database.connections.$name.database");
        if ($path !== '' && $path !== ':memory:') {
            $dir = dirname($path);
            if ($dir !== '' && ! is_dir($dir) && ! @mkdir($dir, 0700, true) && ! is_dir($dir)) {
                throw new RuntimeException("cannot create the database directory $dir");
            }
            if (! file_exists($path)) {
                touch($path);
            }
        }
        $code = Artisan::call('migrate', ['--force' => true, '--database' => $name]);
        if ($code !== 0) {
            throw new RuntimeException('migration failed: '.trim(Artisan::output()));
        }

        return new self(DB::connection($name));
    }

    /** The connection for writes. */
    public function writer(): ConnectionInterface
    {
        return $this->db;
    }

    /** The connection for reads (the same handle, see the class comment). */
    public function reader(): ConnectionInterface
    {
        return $this->db;
    }

    /**
     * Runs `$fn` in one `BEGIN IMMEDIATE` transaction and commits, or rolls back and rethrows.
     *
     * @template T
     *
     * @param  Closure(ConnectionInterface): T  $fn
     * @return T
     */
    public function transaction(Closure $fn): mixed
    {
        return $this->db->transaction($fn);
    }

    /** Starts a transaction to finish with `commit()` or `rollBack()` (Rust `begin`). */
    public function begin(): ConnectionInterface
    {
        $this->db->beginTransaction();

        return $this->db;
    }

    public function commit(): void
    {
        $this->db->commit();
    }

    public function rollBack(): void
    {
        $this->db->rollBack();
    }

    public function close(): void
    {
        DB::disconnect($this->db->getName());
    }

    /** True when `$e` is a UNIQUE violation mentioning `$what` (e.g. `devices.mac`). */
    public static function isUniqueViolation(Throwable $e, string $what): bool
    {
        // SQLite says "UNIQUE constraint failed: <table>.<column>" for both UNIQUE and PRIMARY
        // KEY violations, the two codes sqlx reports as UniqueViolation.
        return $e instanceof QueryException
            && str_contains($e->getMessage(), 'UNIQUE constraint failed')
            && str_contains($e->getMessage(), $what);
    }

    /** Runs an INSERT and returns its rowid (sqlx `last_insert_rowid`). */
    public static function insertId(ConnectionInterface $db, string $sql, array $bindings): int
    {
        $db->insert($sql, $bindings);

        return (int) $db->scalar('SELECT last_insert_rowid()', [], false);
    }

    /**
     * Wraps raw bytes so PDO binds them as a BLOB: Laravel binds strings as TEXT, and a TEXT
     * hash or nonce would fail the schema's `length()` checks and the chain trigger's compare.
     *
     * @return resource
     */
    public static function blob(string $bytes)
    {
        $h = fopen('php://memory', 'w+b');
        if ($h === false) {
            throw new RuntimeException('cannot open a memory stream');
        }
        fwrite($h, $bytes);
        rewind($h);

        return $h;
    }

    /** Rust `str::trim`: strips Unicode White_Space from both ends. */
    public static function trim(string $s): string
    {
        return (string) preg_replace('/^[\p{Z}\x{9}-\x{D}\x{85}]+|[\p{Z}\x{9}-\x{D}\x{85}]+$/u', '', $s);
    }
}
