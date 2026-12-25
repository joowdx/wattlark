import type { PageLayout } from '@/layouts/AppLayout';
import {
    attendants,
    catalogueItems,
    machines,
    paymentMethods,
    phones,
    plugs,
    shops,
} from '@/lib/routes';

/** The pages of Setup in the order of their tabs (019 data-model.md "The seven pages"). */
export const SETUP = {
    machines: {
        name: 'Machines',
        href: machines.index.url,
        tint: '#14566b',
        about: 'The washers and dryers in your shop.',
    },
    plugs: {
        name: 'Plugs',
        href: plugs.index.url,
        tint: '#6b4f14',
        about: 'Smart plugs that tell when a machine runs.',
    },
    items: {
        name: 'Prices',
        href: catalogueItems.index.url,
        tint: '#4B2A86',
        about: 'What the counter sells, and for how much.',
    },
    'payment-methods': {
        name: 'Payments',
        href: paymentMethods.index.url,
        tint: '#14604f',
        about: 'How customers can pay.',
    },
    attendants: {
        name: 'Attendants',
        href: attendants.index.url,
        tint: '#7a2447',
        about: 'The people who work at your counter.',
    },
    phones: {
        name: 'Devices',
        href: phones.index.url,
        tint: '#38388f',
        about: 'Where attendants use the Wattlark app.',
    },
    shop: {
        name: 'Shop',
        href: shops.edit.url,
        tint: '#853b1e',
        about: "The shop's name, time zone and currency.",
    },
};

export type SetupPage = keyof typeof SETUP;

/** The layout of a page of Setup: its name in the window's title and its own colour. */
export function setupLayout(page: SetupPage): PageLayout {
    const { name, tint } = SETUP[page];

    return { title: name, section: 'setup', tint };
}

/** "1 plug", "6 plugs". */
export const counted = (count: number, one: string, many = `${one}s`) =>
    `${count} ${count === 1 ? one : many}`;
