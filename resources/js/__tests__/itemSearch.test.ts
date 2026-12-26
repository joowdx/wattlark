import { describe, expect, it } from 'vitest';
import { searchItems } from '@/lib/itemSearch';
import examples from '../../../tests/fixtures/item_search.json';

// What a search on the Counter finds (025 AS2-7). The app finds the same over the same examples.

const items = examples.names.map((name) => ({ name }));

describe('f025 AS2-7 the search', () => {
    it.each(examples.searches)('$what: "$typed"', ({ typed, found }) => {
        const names = searchItems(items, typed)?.map(({ name }) => name);

        expect(names ?? null).toEqual(found);
    });
});
