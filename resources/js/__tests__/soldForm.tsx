import { render, screen } from '@testing-library/react';
import { vi } from 'vitest';
import ItemForm from '@/components/ItemForm';
import type { Family } from '@/lib/variants';
import Catalogue from '@/pages/Catalogue';
import type { CatalogueItem, ItemKind } from '@/types';
import { item, wideWindow } from './setupPages';

// The price list of a shop with add-ons, and its form and page (024 US1, US3).

const pictures = {
    icons: {
        service: [{ icon: 'stars', name: 'Stars' }],
        product: [{ icon: 'sachet', name: 'Sachet' }],
    },
    colours: [{ colour: 0, name: 'Violet' }],
};

export const sold = (
    id: string,
    name: string,
    kind: ItemKind,
    price: number,
    more: Partial<CatalogueItem> = {},
): CatalogueItem =>
    item({
        id,
        name,
        kind,
        price: { minor: price * 100, text: `₱${price}.00` },
        asks_name: 'no',
        ...(kind === 'product' || kind === 'service'
            ? { sold: 'alone', one_only: kind === 'service' }
            : {}),
        ...(kind === 'product' ? {} : { add_ons: [] }),
        ...more,
    });

export const LIST: CatalogueItem[] = [
    sold('full', 'Full', 'package', 190),
    sold('wash', 'Wash', 'washer', 60),
    sold('dry', 'Dry', 'dryer', 65),
    sold('deep', 'Deep Cleaning', 'service', 299, {
        add_ons: ['water', 'laces'],
    }),
    sold('premium', 'Premium Cleaning', 'service', 499),
    sold('water', 'Water Repellent', 'service', 120, {
        sold: 'add_on',
        offered_by: ['Deep Cleaning', 'Premium Cleaning'],
    }),
    sold('laces', 'New Laces', 'product', 80),
    sold('rush', 'Rush Service', 'service', 100, { sold: 'add_on' }),
    sold('scent', 'Scent', 'product', 10, { sold: 'choice' }),
    sold('soap', 'Soap', 'product', 15, {
        sold: 'choice',
        picked_in: ['Full'],
    }),
    sold('old', 'Old Polish', 'service', 90, { active: false }),
];

export const named = (name: string) => LIST.find((i) => i.name === name)!;

/** A narrow window: its width decides between the rows and the table. */
export const narrowWindow = (media: string) => ({
    ...wideWindow(media),
    matches: !wideWindow(media).matches,
});

/** What a list that opens over the form needs, and jsdom doesn't have. */
export function fakeLayout() {
    vi.stubGlobal('matchMedia', wideWindow);
    vi.stubGlobal(
        'ResizeObserver',
        class {
            observe() {}
            unobserve() {}
            disconnect() {}
        },
    );
    Element.prototype.hasPointerCapture ??= () => false;
    Element.prototype.scrollIntoView ??= () => {};
}

export function showForm(
    kinds: ItemKind[],
    saved?: CatalogueItem,
    items = LIST,
    families: Family[] = [],
) {
    render(
        <ItemForm
            queues={[]}
            onOpen={() => {}}
            shopId="shop-1"
            kinds={kinds}
            pictures={pictures}
            suggestedColour={0}
            items={items}
            families={families}
            currency="PHP"
            item={saved}
            onClose={() => {}}
        />,
    );
}

export function showPrices(items = LIST, families: Family[] = []) {
    const page = (now: CatalogueItem[]) => (
        <Catalogue
            queues={[]}
            items={now}
            families={families}
            kinds={['washer', 'service', 'product']}
            pictures={pictures}
            suggested_colour={0}
        />
    );
    const { rerender } = render(page(items));

    return { now: (changed: CatalogueItem[]) => rerender(page(changed)) };
}

/** The signs beside the name of an item on Prices, without those of its add-ons. */
export const signs = (id: string) =>
    [
        ...document
            .getElementById(`item-${id}`)!
            .querySelectorAll('[data-slot=badge]'),
    ]
        .filter((b) => !b.closest('ul'))
        .map((b) => b.textContent);

export const says = (control: HTMLElement) =>
    (control.getAttribute('aria-describedby') ?? '')
        .split(' ')
        .map((id) => document.getElementById(id)?.textContent)
        .join(' ');

export const group = (name: string) =>
    screen.queryByRole('radiogroup', { name });
