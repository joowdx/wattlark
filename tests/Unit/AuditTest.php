<?php

declare(strict_types=1);

use App\Audit\CanonicalJson;
use App\Audit\Chain;
use App\Audit\ChainedEntry;
use App\Audit\Entry;
use App\Audit\Verification;
use Pdo\Sqlite;

// Port of crates/wattlark-core/tests/audit.rs plus the Rust-generated vectors (research.md R8).

function auditEntry(int $seq, mixed $data): Entry
{
    return new Entry(
        seq: $seq,
        tsMs: 1_700_000_000_000 + $seq,
        actorUserId: 1,
        shopId: 7,
        entity: 'machine',
        entityId: $seq,
        action: 'create',
        data: $data,
    );
}

/** @return list<ChainedEntry> */
function auditBuild(int $n): array
{
    $out = [];
    for ($seq = 1; $seq <= $n; $seq++) {
        $out[] = Chain::chain($out === [] ? null : $out[array_key_last($out)], auditEntry($seq, (object) ['name' => "Washer {$seq}"]));
    }

    return $out;
}

function auditVectors(): stdClass
{
    return json_decode((string) file_get_contents(__DIR__.'/../Fixtures/audit_vectors.json'), false, 512, JSON_THROW_ON_ERROR);
}

test('genesis_prev_hash_is_zeros', function () {
    $c = auditBuild(1);
    expect($c[0]->prevHash)->toBe(Chain::GENESIS)
        ->and($c[0]->prevHash)->toBe(str_repeat("\0", 32));
});

test('appended_chain_verifies', function () {
    $c = auditBuild(5);
    expect($c[1]->prevHash)->toBe($c[0]->hash)
        ->and(Chain::verify($c))->toEqual(Verification::ok(5))
        ->and(Chain::verify([]))->toEqual(Verification::ok(0));
});

test('changed_data_is_detected', function () {
    $c = auditBuild(4);
    $c[2] = $c[2]->withEntry($c[2]->entry->with(data: (object) ['name' => 'Dryer']));
    expect(Chain::verify($c))->toEqual(Verification::broken(3));
});

test('changed_prev_hash_is_detected', function () {
    $c = auditBuild(4);
    $c[1] = new ChainedEntry($c[1]->entry, str_repeat("\x09", 32), $c[1]->hash);
    expect(Chain::verify($c))->toEqual(Verification::broken(2));
});

test('removed_entry_is_detected', function () {
    $c = auditBuild(4);
    array_splice($c, 1, 1);
    expect(Chain::verify($c))->toEqual(Verification::broken(2));
});

test('removed_last_entry_keeps_a_valid_prefix', function () {
    // Truncation is caught by comparing the count with the stored max seq (store level);
    // the chain itself stays valid.
    $c = auditBuild(3);
    array_pop($c);
    expect(Chain::verify($c))->toEqual(Verification::ok(2));
});

test('canonical_json_sorts_keys_without_whitespace', function () {
    $v = CanonicalJson::decode('{"b": 1, "a": {"d": [1, 2], "c": null}, "é": "x"}');
    expect(CanonicalJson::encode($v))->toBe('{"a":{"c":null,"d":[1,2]},"b":1,"é":"x"}');
});

test('hash_depends_on_every_field', function () {
    $base = auditEntry(1, new stdClass);
    $h = Chain::chain(null, $base)->hash;
    $variants = [
        $base->with(tsMs: $base->tsMs + 1),
        $base->with(actorUserId: null),
        $base->with(shopId: null),
        $base->with(entity: 'shop'),
        $base->with(entityId: 2),
        $base->with(action: 'update'),
        $base->with(data: []),
    ];
    foreach ($variants as $v) {
        expect(Chain::chain(null, $v)->hash)->not->toBe($h);
    }
});

test('canonical vector', function (stdClass $case) {
    expect(CanonicalJson::encode($case->input))->toBe($case->canonical)
        ->and(CanonicalJson::encode(CanonicalJson::decode($case->canonical)))->toBe($case->canonical);
})->with(function () {
    foreach (auditVectors()->canonical as $i => $case) {
        yield "#{$i} {$case->canonical}" => [$case];
    }
});

test('chain vector row', function (stdClass $row) {
    $entry = Chain::fromRow([
        'seq' => $row->seq,
        'ts_ms' => $row->ts_ms,
        'actor_user_id' => $row->actor_user_id,
        'shop_id' => $row->shop_id,
        'entity' => $row->entity,
        'entity_id' => $row->entity_id,
        'action' => $row->action,
        'data' => $row->data,
        'prev_hash' => hex2bin($row->prev_hash),
        'hash' => hex2bin($row->hash),
    ]);
    expect(bin2hex(Chain::hashEntry($entry->prevHash, $entry->entry)))->toBe($row->hash)
        ->and(CanonicalJson::encode($entry->entry->data))->toBe($row->data);
})->with(function () {
    foreach (auditVectors()->chain as $row) {
        yield "seq {$row->seq} {$row->entity}/{$row->action}" => [$row];
    }
});

test('the vector chain verifies and the append helper rebuilds it', function () {
    $rows = auditVectors()->chain;
    $entries = [];
    $tail = null;
    foreach ($rows as $row) {
        $entries[] = Chain::fromRow([
            'prev_hash' => hex2bin($row->prev_hash),
            'hash' => hex2bin($row->hash),
        ] + (array) $row);
        $next = Chain::nextRow(
            $tail,
            tsMs: $row->ts_ms,
            actorUserId: $row->actor_user_id,
            shopId: $row->shop_id,
            entity: $row->entity,
            entityId: $row->entity_id,
            action: $row->action,
            data: CanonicalJson::decode($row->data),
        );
        expect($next['seq'])->toBe($row->seq)
            ->and($next['data'])->toBe($row->data)
            ->and(bin2hex($next['prev_hash']))->toBe($row->prev_hash)
            ->and(bin2hex($next['hash']))->toBe($row->hash);
        $tail = $next;
    }
    expect(Chain::verify($entries))->toEqual(Verification::ok(count($rows)));
});

test('the bench.db audit_log verifies with the PHP verifier', function () {
    $path = realpath(__DIR__.'/../Fixtures/bench.db');
    $before = hash_file('sha256', $path);
    $pdo = new Sqlite('sqlite:'.$path, null, null, [Sqlite::ATTR_OPEN_FLAGS => Sqlite::OPEN_READONLY]);
    $rows = $pdo->query('SELECT * FROM audit_log ORDER BY seq')->fetchAll(PDO::FETCH_ASSOC);
    $pdo = null;

    expect($rows)->toHaveCount(5)
        ->and(Chain::verify(array_map(Chain::fromRow(...), $rows)))->toEqual(Verification::ok(5))
        ->and(hash_file('sha256', $path))->toBe($before);
});

test('object and array stay distinct, 0x7f and line separators stay raw', function () {
    expect(CanonicalJson::encode(CanonicalJson::decode('{"a":{},"b":[],"c":[{}]}')))->toBe('{"a":{},"b":[],"c":[{}]}')
        ->and(CanonicalJson::encode("del\x7f ls\u{2028} ps\u{2029} nul\0"))->toBe("\"del\x7f ls\u{2028} ps\u{2029} nul\\u0000\"")
        ->and(CanonicalJson::encode((object) ['10' => 1, '9' => 2, '' => 3]))->toBe('{"":3,"10":1,"9":2}')
        ->and(CanonicalJson::encode(['b' => 1, 'a' => 2]))->toBe('{"a":2,"b":1}')
        ->and(CanonicalJson::encode(PHP_INT_MIN))->toBe('-9223372036854775808');
});

test('unparseable stored data is hashed as a JSON string and short hashes read as 0xff', function () {
    $c = Chain::chain(null, auditEntry(1, 'not json {'));
    $row = [
        'seq' => 1, 'ts_ms' => 1_700_000_000_001, 'actor_user_id' => 1, 'shop_id' => 7,
        'entity' => 'machine', 'entity_id' => 1, 'action' => 'create',
        'data' => 'not json {', 'prev_hash' => Chain::GENESIS, 'hash' => $c->hash,
    ];
    expect(Chain::fromRow($row)->entry->data)->toBe('not json {')
        ->and(Chain::verify([Chain::fromRow($row)]))->toEqual(Verification::ok(1))
        ->and(Chain::fromRow(['hash' => 'short'] + $row)->hash)->toBe(str_repeat("\xff", 32))
        ->and(Chain::verify([Chain::fromRow(['prev_hash' => ''] + $row)]))->toEqual(Verification::broken(1));
});

test('first_bad_seq is min(expected, actual)', function () {
    $c = auditBuild(3);
    $c[1] = $c[1]->withEntry($c[1]->entry->with(seq: 5));
    expect(Chain::verify($c))->toEqual(Verification::broken(2));
    $d = auditBuild(1);
    $d[0] = $d[0]->withEntry($d[0]->entry->with(seq: 0));
    expect(Chain::verify($d))->toEqual(Verification::broken(0));
});
