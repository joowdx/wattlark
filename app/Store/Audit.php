<?php

declare(strict_types=1);

namespace App\Store;

use App\Audit\Chain;
use App\Audit\ChainedEntry;
use App\Audit\Entry;
use App\Audit\Verification;
use Illuminate\Database\ConnectionInterface;

/**
 * Audit log rows (`store/audit.rs`, data-model.md audit_log). Every configuration write calls
 * `append` inside its own transaction (constitution II, FR-029).
 */
final class Audit
{
    /**
     * Appends the entry after the current tail and returns its seq. The tail is read inside the
     * caller's transaction; called outside one, the read and the insert get their own
     * `BEGIN IMMEDIATE`, so seq and prev_hash always come from the real tail.
     */
    public static function append(ConnectionInterface $db, int $tsMs, AuditWrite $w): int
    {
        if ($db->transactionLevel() === 0) {
            return $db->transaction(fn (ConnectionInterface $tx): int => self::append($tx, $tsMs, $w));
        }
        $tail = $db->selectOne('SELECT seq, hash FROM audit_log ORDER BY seq DESC LIMIT 1', [], false);
        $row = Chain::nextRow($tail, $tsMs, $w->actor, $w->shop, $w->entity, $w->entityId, $w->action, $w->data);
        $db->insert(
            'INSERT INTO audit_log (seq, ts_ms, actor_user_id, shop_id, entity, entity_id, action,
                                    data, prev_hash, hash)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)',
            [
                $row['seq'], $row['ts_ms'], $row['actor_user_id'], $row['shop_id'], $row['entity'],
                $row['entity_id'], $row['action'], $row['data'],
                Store::blob($row['prev_hash']), Store::blob($row['hash']),
            ],
        );

        return $row['seq'];
    }

    /** Walks the whole chain (research.md R10). */
    public static function verify(ConnectionInterface $db): Verification
    {
        return Chain::verify(self::chained($db->cursor('SELECT * FROM audit_log ORDER BY seq')));
    }

    /**
     * Newest first.
     *
     * @return list<AuditRow>
     */
    public static function list(ConnectionInterface $db, int $limit, ?int $beforeSeq = null): array
    {
        $rows = $db->select(
            'SELECT * FROM audit_log WHERE seq < ? ORDER BY seq DESC LIMIT ?',
            [$beforeSeq ?? PHP_INT_MAX, $limit],
        );

        return array_map(static function (object $r): AuditRow {
            $e = Chain::fromRow($r)->entry;

            return new AuditRow($e->seq, $e->tsMs, $e->actorUserId, $e->shopId, $e->entity, $e->entityId, $e->action, $e->data);
        }, $rows);
    }

    /**
     * Chains entries in memory (used by tests that build expected values).
     *
     * @param  iterable<Entry>  $entries
     * @return list<ChainedEntry>
     */
    public static function expectedChain(iterable $entries): array
    {
        $out = [];
        $last = null;
        foreach ($entries as $e) {
            $last = Chain::chain($last, $e);
            $out[] = $last;
        }

        return $out;
    }

    /**
     * @param  iterable<object>  $rows
     * @return \Generator<int, ChainedEntry>
     */
    private static function chained(iterable $rows): \Generator
    {
        foreach ($rows as $r) {
            yield Chain::fromRow($r);
        }
    }
}
