<?php

declare(strict_types=1);

// Ported from crates/wattlark-server/src/ui/labels.rs (tests).

use App\Domain\EventKind;
use App\Domain\GapCause;
use App\Support\Labels;

test('every_code_has_a_label', function () {
    foreach (Labels::STATES as $s) {
        expect(Labels::state($s))->not->toBe('Unknown state', $s);
    }
    foreach (EventKind::cases() as $k) {
        expect(Labels::kind($k))->not->toBe('')
            ->and(Labels::kindCode($k->value))->toBe(Labels::kind($k));
    }
    foreach (GapCause::cases() as $c) {
        expect(Labels::cause($c))->not->toBe('')
            ->and(Labels::causeCode($c->value))->toBe(Labels::cause($c));
    }
    foreach (Labels::ERROR_CODES as $code) {
        expect(Labels::error($code))->not->toBe(Labels::error('no_such_code'), $code);
    }
    expect(Labels::ERROR_CODES)->toHaveCount(18)
        ->and(Labels::accountStatus('needs_password'))->not->toBe('');
});

test('unknown_codes_still_read_as_words', function () {
    expect(Labels::kindCode('new_kind'))->toStartWith('Other event')
        ->and(Labels::causeCode('new_cause'))->toStartWith('Other cause');
});

test('shared_labels_cover_states_kinds_and_causes', function () {
    $l = Labels::shared();
    expect($l['states']['gap'])->toBe('Not recording')
        ->and($l['causes']['plug_unreachable'])->toBe('Plug not answering on the network')
        ->and($l['kinds']['relay_off'])->toBe('Relay switched off')
        ->and(array_keys($l['causes']))->toBe(array_map(fn (GapCause $c) => $c->value, GapCause::cases()))
        ->and(array_keys($l['kinds']))->toBe(array_map(fn (EventKind $k) => $k->value, EventKind::cases()));
});

test('the_other_words', function () {
    expect(Labels::machineKind('dryer'))->toBe('Dryer')
        ->and(Labels::machineKind('x'))->toBe('Machine')
        ->and(Labels::vendor('tplink'))->toBe('TP-Link (Tapo)')
        ->and(Labels::auditEntity('device'))->toBe('Plug')
        ->and(Labels::auditAction('set_password'))->toBe('password re-entered')
        ->and(Labels::auditAction('x'))->toBe('changed')
        ->and(Labels::accountStatus('ok'))->toBe('OK')
        ->and(Labels::error('nope'))->toBe('The server refused the action.');
});
