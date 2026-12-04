<?php

declare(strict_types=1);

namespace App\Import;

use PDO;
use Pdo\Sqlite;
use RuntimeException;

/**
 * Per-table checksum of a migration run (data-model.md Migration run `tables`): SHA-256 over
 * every row in primary-key order, columns in schema order, each value as a one-byte type tag, an
 * 8-byte big-endian length and its bytes. Integers are 8 bytes big-endian and reals their IEEE
 * 754 double, big-endian, so the checksum depends on the stored values only, never on the file's
 * page layout or rowids (VACUUM may renumber those).
 */
final class TableChecksum
{
    /** Ordinary tables of a database, by name; SQLite's own and Laravel's `migrations` are left out. */
    public static function tables(Sqlite $db): array
    {
        $names = $db->query(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\'
                AND name <> 'migrations' ORDER BY name",
        )->fetchAll(PDO::FETCH_COLUMN);

        return array_map('strval', $names);
    }

    public static function count(Sqlite $db, string $table): int
    {
        return (int) $db->query('SELECT count(*) FROM '.self::ident($table))->fetchColumn();
    }

    /** Lowercase hex SHA-256 of the table's rows. */
    public static function of(Sqlite $db, string $table): string
    {
        $cols = $db->query('SELECT name, pk FROM pragma_table_info('.$db->quote($table).') ORDER BY cid')
            ->fetchAll(PDO::FETCH_ASSOC);
        if ($cols === []) {
            throw new RuntimeException("no table $table");
        }
        $pk = array_filter($cols, static fn (array $c): bool => (int) $c['pk'] > 0);
        usort($pk, static fn (array $a, array $b): int => (int) $a['pk'] <=> (int) $b['pk']);
        // A table without a primary key is ordered by every column, so the order never depends on rowids.
        $order = array_map(static fn (array $c): string => self::ident((string) $c['name']), $pk === [] ? $cols : $pk);

        $select = [];
        foreach ($cols as $c) {
            $col = self::ident((string) $c['name']);
            $select[] = "typeof($col)";
            $select[] = $col;
        }
        $stmt = $db->query('SELECT '.implode(', ', $select).' FROM '.self::ident($table).' ORDER BY '.implode(', ', $order));

        $ctx = hash_init('sha256');
        while (($row = $stmt->fetch(PDO::FETCH_NUM)) !== false) {
            for ($i = 0, $n = count($row); $i < $n; $i += 2) {
                hash_update($ctx, self::encode((string) $row[$i], $row[$i + 1]));
            }
        }

        return hash_final($ctx);
    }

    private static function encode(string $type, mixed $value): string
    {
        [$tag, $bytes] = match ($type) {
            'null' => ['N', ''],
            'integer' => ['I', pack('J', (int) $value)],
            'real' => ['R', pack('E', (float) $value)],
            'text' => ['T', (string) $value],
            'blob' => ['B', (string) $value],
            default => throw new RuntimeException("unknown SQLite type $type"),
        };

        return $tag.pack('J', strlen($bytes)).$bytes;
    }

    private static function ident(string $name): string
    {
        return '"'.str_replace('"', '""', $name).'"';
    }
}
