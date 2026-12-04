<?php

declare(strict_types=1);

// Ported from crates/wattlark-core/tests/mac.rs.

use App\Domain\Mac;
use App\Domain\MacError;

test('normalises_colon_dash_and_bare_forms', function () {
    foreach (['aa:bb:cc:dd:ee:0f', 'AA-BB-CC-DD-EE-0F', 'aabbccddee0f', ' Aa:bB:cc:DD:ee:0F '] as $s) {
        expect((string) Mac::parse($s))->toBe('AA:BB:CC:DD:EE:0F', "input {$s}");
    }
});

test('equal_after_normalising', function () {
    $a = Mac::parse('aa-bb-cc-dd-ee-ff');
    $b = Mac::parse('AA:BB:CC:DD:EE:FF');
    expect($a->equals($b))->toBeTrue()
        ->and($a)->toEqual($b);
});

test('rejects_invalid_input', function () {
    foreach ([
        '',
        'aa:bb:cc:dd:ee',
        'aa:bb:cc:dd:ee:ff:00',
        'gg:bb:cc:dd:ee:ff',
        'aa:bb-cc:dd:ee:ff',
        'aa.bb.cc.dd.ee.ff',
        'aabbccddeef',
        '+a:bb:cc:dd:ee:ff',
    ] as $s) {
        expect(fn () => Mac::parse($s))->toThrow(MacError::class);
    }
});

test('serde_round_trip_uses_normal_form', function () {
    $m = Mac::fromJson(json_decode('"aa-bb-cc-dd-ee-ff"'));
    expect(json_encode($m))->toBe('"AA:BB:CC:DD:EE:FF"')
        ->and(fn () => Mac::fromJson(json_decode('"nope"')))->toThrow(MacError::class);
});
