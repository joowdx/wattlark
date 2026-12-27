import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Catalogue from '@/pages/Catalogue';
import type { CatalogueItem, ItemKind } from '@/types';
import { inShop, item, server, wideWindow } from './setupPages';

// Prices: in which order the kinds of items are sold (028 US6).

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
    server.to = '';
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const KINDS: ItemKind[] = ['washer', 'dryer', 'package', 'service', 'product'];
const WASH = item();
const SOAP = item({ id: 'i2', name: 'Soap', kind: 'product' });

function show() {
    const page = (items: CatalogueItem[], kinds: ItemKind[]) => (
        <Catalogue
            items={items}
            families={[]}
            kinds={kinds}
            queues={[]}
            pictures={{ icons: { service: [], product: [] }, colours: [] }}
            suggested_colour={0}
        />
    );
    const { rerender } = render(page([WASH, SOAP], KINDS));
    press('Order');

    return (items: CatalogueItem[], kinds: ItemKind[]) =>
        rerender(page(items, kinds));
}

const press = (name: string) =>
    fireEvent.click(screen.getByRole('button', { name }));
const order = () =>
    within(screen.getByRole('dialog'))
        .getAllByRole('listitem')
        .map((l) => l.textContent);
const list = () =>
    within(screen.getByRole('table'))
        .getAllByRole('button', { name: /^Edit / })
        .map((b) => b.getAttribute('aria-label'));

describe('the order of the kinds', () => {
    it('f028 AS6-1 has all five, each with buttons to move it', () => {
        show();
        expect(order()).toEqual([
            'Wash',
            'Dry',
            'Packages',
            'Services',
            'Products',
        ]);

        press('Move Packages up');
        expect(screen.getByText('Packages, now 2 of 5')).toBeTruthy();
        expect(document.activeElement).toBe(
            screen.getByRole('button', { name: 'Move Packages up' }),
        );
        press('Move Packages up');
        expect(screen.getByText('Packages, now 1 of 5')).toBeTruthy();
        // It is the first one, so its other button has the focus.
        expect(document.activeElement).toBe(
            screen.getByRole('button', { name: 'Move Packages down' }),
        );
        expect(order()).toEqual([
            'Packages',
            'Wash',
            'Dry',
            'Services',
            'Products',
        ]);
    });

    it('f028 AS6-2 is saved whole, and the list follows it', () => {
        const now = show();

        for (let at = 4; at > 0; at--) {
            press('Move Products up');
        }

        press('Save');
        const kinds = ['product', 'washer', 'dryer', 'package', 'service'];
        expect(server.to).toBe('/shops/shop-1/kinds/order');
        expect(server.sent).toEqual({ kinds });

        now([SOAP, WASH], kinds as ItemKind[]);
        act(() => server.save({}));
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(list()).toEqual(['Edit Soap', 'Edit Wash']);
        press('Order');
        expect(order()[0]).toBe('Products');
    });

    it('f028 AS6-3 closed without saving, nothing has changed', () => {
        show();
        press('Move Dry up');
        press('Cancel');
        expect(server.to).toBe('');
        press('Order');
        expect(order()[0]).toBe('Wash');
    });
});
