import { describe, expect, it } from 'vitest';
import { sentPack } from '@/lib/packs';
import { askedPackages, newUse, sentUses } from '@/lib/usesForm';
import type { DraftUse } from '@/lib/usesForm';
import { usersText } from '@/lib/usesText';
import type { CatalogueItem, UsedBy } from '@/types';
import { sold } from './soldForm';

// What the form of an item sends of its uses, and when it asks about a package (027).

describe('f027 AS1-1 a typed amount', () => {
    it('f027 AS1-1 that cannot be read is never sent as nothing', () => {
        const sent = (amount: string) =>
            sentUses([{ ...newUse('a'), amount }])[0].amount;
        expect(['1', ' 5 ', '', '1.5', '-2', '999999999999'].map(sent)).toEqual(
            [1, 5, -1, -1, -1, 100_001],
        );
    });
});

describe('f027 AS6-1 a typed pack', () => {
    it('f027 AS6-1 is nothing when empty, and refused when half typed', () => {
        expect(sentPack({ name: ' ', units: '' })).toBeNull();
        expect(sentPack({ name: ' jug ', units: ' 4000 ' })).toEqual({
            name: 'jug',
            units: 4000,
        });
        expect(sentPack({ name: 'jug', units: 'x' })).toEqual({
            name: 'jug',
            units: 0,
        });
    });
});

describe('f027 AS3-5 how many use a product', () => {
    const user = (name: string, family: UsedBy['family'] = null): UsedBy => ({
        item_id: name,
        name,
        amount: 1,
        family,
    });

    it('f027 AS3-5 counts an item with variants once', () => {
        const shoes = { id: 'shoes', name: 'Shoes' };
        expect(usersText([])).toBe('Nothing uses it yet');
        expect(
            usersText([user('Shoes, A', shoes), user('Shoes, B', shoes)]),
        ).toBe('Used by 1 service');
    });
});

describe('f027 AS4-3 a package that already holds a product', () => {
    const wash = sold('wash', 'Wash', 'washer', 60);
    const ariel = sold('ariel', 'Ariel', 'product', 12);
    const always = (id: string) => ({
        name: null,
        quantity: 1,
        items: [id],
        usual: id,
    });
    const asked = (
        box: Partial<CatalogueItem> = {},
        row = wash,
        use: DraftUse = newUse('ariel'),
    ) =>
        askedPackages(
            [row],
            [use],
            [
                row,
                ariel,
                sold('full', 'Full', 'package', 190, {
                    parts: [always('wash'), always('ariel')],
                    ...box,
                }),
            ],
        ).map(({ box: { name }, holds }) => [name, holds]);

    it('f027 AS4-3 is asked about, by the name of what is always in it', () => {
        expect(asked()).toEqual([['Full', 'Ariel']]);
    });

    it('f027 AS4-3 is not when there is nothing to decide', () => {
        const uses = [
            { item_id: 'ariel', name: 'Ariel', unit: null, amount: 1 },
        ];
        expect(asked({ parts: [always('wash')] })).toEqual([]);
        expect(asked({ active: false })).toEqual([]);
        expect(asked({}, { ...wash, uses })).toEqual([]);
        expect(
            asked({ left_out: [{ part: 'wash', item_id: 'ariel' }] }),
        ).toEqual([]);
        // The variant in the package uses none of it.
        expect(
            asked({}, wash, { ...newUse('ariel'), same: false, amount: '0' }),
        ).toEqual([]);
    });
});
