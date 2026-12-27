import {
    act,
    cleanup,
    fireEvent,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { CatalogueItem } from '@/types';
import { inShop, server } from './setupPages';
import { fakeLayout, narrowWindow, showPrices, sold } from './soldForm';
import { FAMILIES, press, VARIED } from './variantForm';

// Deleting what was never sold, and the active and retired items apart (030).

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    server.to = '';
    server.sent = {};
    inShop();
    fakeLayout();
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const LIST: CatalogueItem[] = [
    sold('basic', 'Basic', 'service', 200, { never_sold: true }),
    sold('fold', 'Fold', 'service', 40, { never_sold: false }),
    sold('surf', 'Surf', 'product', 10, {
        never_sold: true,
        on_hand: 1200,
        unit: 'ml',
        goes_from: ['Fold', 'Wash'],
    }),
    sold('old', 'Old Polish', 'service', 90, {
        active: false,
        never_sold: true,
    }),
    sold('gone', 'Old Glue', 'product', 90, {
        active: false,
        never_sold: false,
        sold: 'not_sold',
        price: null,
    }),
];

const row = (id: string) => document.getElementById(`item-${id}`);
const buttons = (id: string) =>
    within(row(id)!)
        .getAllByRole('button')
        .map((b) => b.textContent);
const view = (name: RegExp) => screen.getByRole('radio', { name });
const question = () => screen.getByRole('alertdialog').textContent;

/** What the menu of an item offers, in a narrow window. */
function menu(name: string) {
    fireEvent.keyDown(
        screen.getByRole('button', { name: `Actions for ${name}` }),
        { key: 'Enter' },
    );

    return screen.getAllByRole('menuitem').map((i) => i.textContent);
}

describe('deleting an item', () => {
    it('f030 AS1-3 only what was never sold can be deleted', () => {
        showPrices(LIST);
        expect(buttons('basic')).toEqual(['Edit', 'Delete']);
        expect(buttons('fold')).toEqual(['Edit', 'Retire']);
        fireEvent.click(view(/Retired/));
        expect(buttons('old')).toEqual(['Edit', 'Put back', 'Delete']);
        expect(buttons('gone')).toEqual(['Edit', 'Put back']);
    });

    it.each([
        ['Basic', ['Edit', 'Delete']],
        ['Fold', ['Edit', 'Retire']],
    ])('f030 AS1-3 the menu of %s in a narrow window', (name, offers) => {
        vi.stubGlobal('matchMedia', narrowWindow);
        showPrices(LIST);
        expect(menu(name)).toEqual(offers);
    });

    it('f030 SC-001 three taps delete an item in a narrow window', () => {
        vi.stubGlobal('matchMedia', narrowWindow);
        showPrices(LIST);
        menu('Basic');
        fireEvent.click(screen.getByRole('menuitem', { name: 'Delete' }));
        press('Delete');
        expect(server.to).toBe('/items/basic');
    });

    it('f030 AS1-4 an item with variants is deleted as a whole', () => {
        const spray = (never_sold: boolean) =>
            VARIED.map((i) =>
                i.family === 'spray'
                    ? { ...i, never_sold, goes_from: ['Premium Cleaning'] }
                    : i,
            );
        showPrices(spray(false), FAMILIES);
        expect(screen.queryByRole('button', { name: /^Delete/ })).toBeNull();
        cleanup();

        showPrices(spray(true), FAMILIES);
        expect(screen.getAllByRole('button', { name: /^Delete/ })).toHaveLength(
            1,
        );
        press('Delete Linen Spray');
        expect(question()).toContain(
            'Premium Cleaning offers or uses it, and will no longer have it.',
        );
        press('Delete');
        expect(server.to).toBe('/items/small');
    });

    it('f030 AS1-2 the question says what goes, and Cancel changes nothing', () => {
        showPrices(LIST);
        press('Delete Basic');
        expect(question()).toContain('Delete Basic?This cannot be undone.');
        press('Cancel');
        expect(screen.queryByRole('alertdialog')).toBeNull();
        expect(server.to).toBe('');
    });

    it('f030 AS1-6 the question names what has it, and the units on hand', () => {
        showPrices(LIST);
        press('Delete Surf');
        expect(question()).toContain(
            'Fold and Wash offer or use it, and will no longer have it.',
        );
        expect(question()).toContain(
            'What is on hand, 1,200 ml, leaves the stock list.',
        );
    });
});

describe('the active and the retired items', () => {
    it('f030 SC-003 no retired item is listed when Prices opens', () => {
        showPrices(LIST);
        const listed = LIST.filter(({ id }) => row(id));
        expect(listed.filter(({ active }) => !active)).toEqual([]);
        expect(listed).toHaveLength(3);
    });

    it('f030 AS2-1 Active is chosen first, and both say how many they have', () => {
        showPrices(LIST);
        expect(view(/Active/).getAttribute('aria-checked')).toBe('true');
        expect(view(/Active/).textContent).toBe('Active (3)');
        expect(view(/Retired/).textContent).toBe('Retired (2)');
        expect(row('fold')).not.toBeNull();
        expect(row('old')).toBeNull();
    });

    it('f030 AS2-2 Retired has only those, the Not sold ones apart', () => {
        showPrices(LIST);
        fireEvent.click(view(/Retired/));
        expect(row('fold')).toBeNull();
        expect(row('old')).not.toBeNull();
        const apart = screen.getByRole('region', { name: 'Not sold' });
        expect(apart.contains(row('gone'))).toBe(true);
        expect(apart.contains(row('old'))).toBe(false);
    });

    it('f030 AS2-3 an item changes views, and the chosen view stays', () => {
        const as = (active: boolean) =>
            LIST.map((i) => (i.id === 'fold' ? { ...i, active } : i));
        const prices = showPrices(LIST);
        prices.now(as(false));
        expect(row('fold')).toBeNull();
        expect(view(/Active/).getAttribute('aria-checked')).toBe('true');
        fireEvent.click(view(/Retired \(3\)/));
        expect(row('fold')).not.toBeNull();

        prices.now(as(true));
        expect(row('fold')).toBeNull();
        expect(view(/Retired \(2\)/).getAttribute('aria-checked')).toBe('true');
    });

    it('f030 AS2-5 an added item is shown with the active ones', () => {
        const prices = showPrices(LIST);
        fireEvent.click(view(/Retired/));
        press('Add item');
        fireEvent.change(screen.getByLabelText('Name'), {
            target: { value: 'New' },
        });
        press('Add the item');
        act(() => server.save({}));
        prices.now([...LIST, sold('new', 'New', 'service', 20)]);
        expect(view(/Active/).getAttribute('aria-checked')).toBe('true');
        expect(row('new')).not.toBeNull();
    });

    it('f030 AS2-4 a view with nothing in it says so', () => {
        showPrices(LIST.filter(({ active }) => active));
        fireEvent.click(view(/Retired/));
        expect(screen.getByText('No retired items.')).toBeTruthy();
        cleanup();

        showPrices(LIST.filter(({ active }) => !active));
        expect(screen.getByText('No active items.')).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Add item' })).toBeTruthy();
    });

    it('f030 AS2-6 a retired variant stays inside its active item', () => {
        showPrices(
            VARIED.map((i) => (i.id === 'small' ? { ...i, active: false } : i)),
            FAMILIES,
        );
        fireEvent.click(
            within(row('spray')!).getByRole('button', { name: /variant/i }),
        );
        expect(row('small')).not.toBeNull();
    });
});
