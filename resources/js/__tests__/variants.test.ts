import { describe, expect, it } from 'vitest';
import { pickedVariant, valueTiles } from '@/lib/variants';
import type { FamilyOption, Variant } from '@/lib/variants';
import examples from '../../../tests/fixtures/variants.json';

// What can be picked next, what it costs and why not (025 AS2-2, AS2-3, AS2-13). The app decides the
// same over the same examples. In them, the id of a value is its name.

type Example = {
    options: { name: string; values: string[] }[];
    variants: Variant[];
};

const items = examples.items as Record<string, Example>;

const optionsOf = ({ options }: Example): FamilyOption[] =>
    options.map(({ name, values }) => ({
        id: name,
        name,
        values: values.map((value) => ({ id: value, name: value })),
    }));

describe('f025 AS2-3 what can be picked next', () => {
    it.each(examples.picks)('$what', ({ item, picked, tiles, variant }) => {
        const { variants, ...example } = items[item];
        const options = optionsOf({ variants, ...example });
        const shown = valueTiles(options, variants, picked);

        expect(
            shown.map((values) =>
                values.map(({ value, ...tile }) => ({
                    ...tile,
                    value: value.name,
                })),
            ),
        ).toEqual(tiles);
        expect(pickedVariant(variants, picked)?.id ?? null).toBe(variant);
    });
});
