<?php

declare(strict_types=1);

namespace App\Audit;

use JsonException;

/**
 * The audit hash chain (port of `wattlark_core::audit` and the pure parts of
 * `wattlark_server::store::audit`; compat.md section 2, research.md R8).
 *
 * `hash = sha256(prev_hash ‖ canonical_json({action, actor, data, entity, entity_id, seq, shop,
 * ts_ms}))`; the first entry's prev_hash is 32 zero bytes.
 */
final class Chain
{
    public const string GENESIS = "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";

    /** What a stored hash of the wrong length reads as during verification. */
    public const string BAD_HASH = "\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff";

    /** @return string 32 raw bytes */
    public static function hashEntry(string $prevHash, Entry $e): string
    {
        $body = CanonicalJson::encode([
            'seq' => $e->seq,
            'ts_ms' => $e->tsMs,
            'actor' => $e->actorUserId,
            'shop' => $e->shopId,
            'entity' => $e->entity,
            'entity_id' => $e->entityId,
            'action' => $e->action,
            'data' => $e->data,
        ]);

        return hash('sha256', $prevHash.$body, true);
    }

    /** Chains `$entry` after `$prev` (null for the first entry). */
    public static function chain(?ChainedEntry $prev, Entry $entry): ChainedEntry
    {
        $prevHash = $prev === null ? self::GENESIS : $prev->hash;

        return new ChainedEntry($entry, $prevHash, self::hashEntry($prevHash, $entry));
    }

    /**
     * Walks entries in seq order: seq must run 1, 2, 3 … with no gaps, each prev_hash must be the
     * previous hash (zeros first) and each hash must match its content.
     *
     * @param  iterable<ChainedEntry>  $entries
     */
    public static function verify(iterable $entries): Verification
    {
        $prev = self::GENESIS;
        $n = 0;
        foreach ($entries as $c) {
            $expected = $n + 1;
            if ($c->entry->seq !== $expected
                || $c->prevHash !== $prev
                || ! hash_equals(self::hashEntry($c->prevHash, $c->entry), $c->hash)) {
                return Verification::broken(min($expected, $c->entry->seq));
            }
            $prev = $c->hash;
            $n++;
        }

        return Verification::ok($n);
    }

    /**
     * Reads an `audit_log` row (array or object with the column names). A hash or prev_hash that
     * is not 32 bytes reads as 0xff × 32; data that does not parse is kept as a string, so it
     * hashes as a JSON string and fails verification.
     *
     * @param  array<string, mixed>|object  $row
     */
    public static function fromRow(array|object $row): ChainedEntry
    {
        $r = (array) $row;
        $to32 = static fn (mixed $h): string => is_string($h) && strlen($h) === 32 ? $h : self::BAD_HASH;

        return new ChainedEntry(
            new Entry(
                seq: (int) $r['seq'],
                tsMs: (int) $r['ts_ms'],
                actorUserId: $r['actor_user_id'] === null ? null : (int) $r['actor_user_id'],
                shopId: $r['shop_id'] === null ? null : (int) $r['shop_id'],
                entity: (string) $r['entity'],
                entityId: (int) $r['entity_id'],
                action: (string) $r['action'],
                data: self::parseData((string) $r['data']),
            ),
            $to32($r['prev_hash']),
            $to32($r['hash']),
        );
    }

    /**
     * The next `audit_log` row to insert after `$tail` (the current last row with at least `seq`
     * and `hash`, or null for an empty log), as `store::audit::append` computes it. A tail hash
     * that is not 32 bytes chains from GENESIS, as in Rust. `data` is stored canonicalised.
     *
     * @param  array<string, mixed>|object|null  $tail
     * @return array{seq: int, ts_ms: int, actor_user_id: ?int, shop_id: ?int, entity: string, entity_id: int, action: string, data: string, prev_hash: string, hash: string}
     */
    public static function nextRow(
        array|object|null $tail,
        int $tsMs,
        ?int $actorUserId,
        ?int $shopId,
        string $entity,
        int $entityId,
        string $action,
        mixed $data,
    ): array {
        if ($tail === null) {
            [$seq, $prevHash] = [1, self::GENESIS];
        } else {
            $t = (array) $tail;
            $seq = (int) $t['seq'] + 1;
            $prevHash = is_string($t['hash']) && strlen($t['hash']) === 32 ? $t['hash'] : self::GENESIS;
        }
        $entry = new Entry($seq, $tsMs, $actorUserId, $shopId, $entity, $entityId, $action, $data);

        return [
            'seq' => $seq,
            'ts_ms' => $tsMs,
            'actor_user_id' => $actorUserId,
            'shop_id' => $shopId,
            'entity' => $entity,
            'entity_id' => $entityId,
            'action' => $action,
            'data' => CanonicalJson::encode($data),
            'prev_hash' => $prevHash,
            'hash' => self::hashEntry($prevHash, $entry),
        ];
    }

    /** Stored data back to a value: `serde_json::from_str(&data).unwrap_or(Value::String(data))`. */
    public static function parseData(string $data): mixed
    {
        try {
            return CanonicalJson::decode($data);
        } catch (JsonException) {
            return $data;
        }
    }
}
