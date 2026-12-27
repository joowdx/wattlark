import { describe, expect, it } from 'vitest';
import { amountText, manyOf, packsText, together } from '@/lib/packs';
import examples from '../../../tests/fixtures/packs.json';

// The app reads the same examples.
describe('f027 AS6-2 what is typed in packs and units makes', () => {
    it.each(examples.typed)(
        '$what',
        ({ holds, packs, units, together: made }) =>
            expect(together({ units: holds }, packs, units)).toBe(made),
    );
});

describe('f027 AS6-3 units are shown in packs too', () => {
    it.each(examples.shown)('$what', ({ units, unit, pack, amount, packs }) => {
        expect(amountText(units, unit)).toBe(amount);
        expect(packsText(units, unit, pack)).toBe(packs);
    });

    it('names more than one pack', () => {
        const named = ['jug', 'box', 'pouch', 'glass'];
        expect(named.map((name) => manyOf({ name, units: 2 }))).toEqual([
            'jugs',
            'boxes',
            'pouches',
            'glasses',
        ]);
    });
});
