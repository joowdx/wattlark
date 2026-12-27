import type { PageLayout } from '@/layouts/AppLayout';
import {
    attendants,
    catalogueItems,
    machines,
    paymentMethods,
    phones,
    meters,
    shopQueues,
    shops,
} from '@/lib/routes';
import type { Machine } from '@/types';

/** The pages of Setup in the order of their tabs (019 data-model.md "The seven pages"). */
export const SETUP = {
    machines: {
        name: 'Machines',
        href: machines.index.url,
        tint: '#14566b',
        about: 'The washers and dryers in your shop.',
    },
    meters: {
        name: 'Meters',
        href: meters.index.url,
        tint: '#6b4f14',
        about: 'What tells the server when a machine runs.',
    },
    items: {
        name: 'Prices',
        href: catalogueItems.index.url,
        tint: '#4B2A86',
        about: 'What the counter sells, and for how much.',
    },
    queues: {
        name: 'Queues',
        href: shopQueues.index.url,
        tint: '#5a3a14',
        about: 'Where the work of an order waits, and its steps.',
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

/** What opens Add meter when it ends the address of Meters; the server's next steps end in it too. */
export const ADD = '#add';
export const addMeterUrl = (shopId: string) => meters.index.url(shopId) + ADD;

/** Whether a new meter can go on a machine: it is in use and has none. */
export const canTakeMeter = (machine: Machine) =>
    machine.active && machine.channel_id === null;
