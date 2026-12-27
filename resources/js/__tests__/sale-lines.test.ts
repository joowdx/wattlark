import { expect, it } from 'vitest';
import { startingAsks } from '@/lib/asks';
import { NOTHING } from '@/lib/linePhotos';
import { onSaleNow } from '@/lib/offers';
import { lineNow } from '@/lib/saleLines';
import type { CounterItem, PackagePart } from '@/types';

const service = (
    id: string,
    name: string,
    more: Partial<CounterItem> = {},
): CounterItem => ({
    id,
    kind: 'service',
    name,
    price: { minor: 10_000, text: '₱100.00' },
    ...startingAsks('service'),
    tracked: false,
    asks_photo: 'optional',
    icon: null,
    unit: null,
    on_hand: null,
    low: null,
    colour: null,
    ...more,
});

it('024 keeps the photos of two choices of one name apart', () => {
    const pair: PackagePart = {
        name: 'Shoes',
        items: ['suede', 'mesh'],
        usual: 'suede',
        quantity: 1,
    };
    const both = service('both', 'Two pairs', {
        kind: 'package',
        asks_photo: 'no',
        parts: [pair, pair],
    });
    const items = [both, service('suede', 'Suede'), service('mesh', 'Mesh')];
    const { askers } = lineNow(
        {
            key: 1,
            item_id: 'both',
            quantity: '1',
            picks: ['suede', 'suede'],
            choices: ['Shoes', 'Shoes'],
            units: [1],
        },
        onSaleNow(items, []),
        (of, units) =>
            units.map((unit) => ({ key: `${of}:${unit}`, taken: NOTHING })),
        () => ({}),
    );
    const keys = askers.flatMap(({ pieces }) => pieces.map(({ key }) => key));

    expect(keys).toHaveLength(2);
    expect(new Set(keys).size).toBe(2);
});
