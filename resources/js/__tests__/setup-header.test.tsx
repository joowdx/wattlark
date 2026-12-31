import { cleanup, render, screen, within } from '@testing-library/react';
import type { ReactElement } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Attendants from '@/pages/Attendants';
import Catalogue from '@/pages/Catalogue';
import Machines from '@/pages/Machines';
import PaymentMethods from '@/pages/PaymentMethods/Index';
import Phones from '@/pages/Phones';
import Queues from '@/pages/Queues';
import ShopsSettings from '@/pages/Shops/Settings';
import type {
    Attendant,
    CatalogueItem,
    Machine,
    MeterRow,
    PaymentMethodRow,
    PhoneRow,
    QueueInUse,
} from '@/types';
import { metersPage } from './metersPage';
import {
    attendant,
    inShop,
    item,
    machine,
    many,
    method,
    phone,
    queue,
    meter,
    wideWindow,
} from './setupPages';

// The header the pages of Setup share (019 contracts/web-ui.md "SetupHeader").

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const machines = (rows: Machine[]) => (
    <Machines machines={rows} meters={[]} kinds={[]} profiles={[]} />
);
const meters = (count: number, more: Partial<MeterRow> = {}) =>
    metersPage({ meters: many(count, (id) => meter({ ...id, ...more })) });
const prices = (rows: CatalogueItem[]) => (
    <Catalogue
        queues={[]}
        families={[]}
        items={rows}
        kinds={['washer']}
        pictures={{ icons: { service: [], product: [] }, colours: [] }}
        suggested_colour={0}
    />
);
const queues = (rows: QueueInUse[]) => <Queues queues={rows} revision={1} />;
const payments = (rows: PaymentMethodRow[]) => (
    <PaymentMethods methods={rows} />
);
const attendants = (rows: Attendant[]) => <Attendants attendants={rows} />;
const devices = (rows: PhoneRow[]) => (
    <Phones
        phones={rows}
        fingerprint="abcd"
        newest_release={null}
        server_version="0.4.0"
    />
);
const shop = () => (
    <ShopsSettings
        time_zones={['Asia/Manila']}
        old={{ name: 'Not saved', currency: 'USD' }}
        currency_locked
        icon_limit={{ bytes: 10, message: 'Too large.' }}
    />
);

/** The header of a page: its words from top to bottom, and its picture. */
function header(page: ReactElement) {
    cleanup();
    render(page);
    const top = document.querySelector<HTMLElement>('[data-part=header]')!;
    const [label, now, about] = [...top.querySelectorAll('p')].map(
        (p) => p.textContent,
    );
    const name = within(top).getByRole('heading', { level: 1 }).textContent;

    return {
        words: [label, name, now, about],
        picture: top.querySelector('[data-setup-picture]'),
    };
}

const now = (page: ReactElement) => header(page).words[2];

const PAGES = [
    {
        key: 'machines',
        name: 'Machines',
        about: 'The washers and dryers in your shop.',
        full: machines(many(6, machine)),
        fullNow: '6 in use',
        empty: machines([]),
        emptyNow: '0 in use',
    },
    {
        key: 'meters',
        name: 'Meters',
        about: 'What tells the server when a machine runs.',
        full: meters(6),
        fullNow: '6 meters',
        empty: meters(0),
        emptyNow: '0 meters',
    },
    {
        key: 'items',
        name: 'Prices',
        about: 'What the counter sells, and for how much.',
        full: prices(many(6, item)),
        fullNow: '6 items · in PHP',
        empty: prices([]),
        emptyNow: '0 items · in PHP',
    },
    {
        key: 'queues',
        name: 'Queues',
        about: 'Where the work of an order waits, and its steps.',
        full: queues(many(2, queue)),
        fullNow: '3 queues',
        empty: queues([]),
        emptyNow: '1 queue',
    },
    {
        key: 'payment-methods',
        name: 'Payments',
        about: 'How customers can pay.',
        full: payments(many(2, method)),
        fullNow: '3 ways to pay',
        empty: payments([]),
        emptyNow: '1 way to pay',
    },
    {
        key: 'attendants',
        name: 'Attendants',
        about: 'The people who work at your counter.',
        full: attendants(many(3, attendant)),
        fullNow: '3 attendants',
        empty: attendants([]),
        emptyNow: '0 attendants',
    },
    {
        key: 'phones',
        name: 'Devices',
        about: 'Where attendants use the Wattlark app.',
        full: devices(many(2, phone)),
        fullNow: '2 devices',
        empty: devices([]),
        emptyNow: '0 devices',
    },
    {
        key: 'shop',
        name: 'Shop',
        about: "The shop's name, time zone and currency.",
        full: shop(),
        fullNow: 'Main · PHP',
        empty: shop(),
        emptyNow: 'Main · PHP',
    },
];

describe('the header of a Setup page', () => {
    it.each(PAGES)(
        'f019 AS1-2 $name has its picture, its name and two lines',
        ({ key, name, about, full, fullNow }) => {
            const { words, picture } = header(full);

            expect(words).toEqual(['Setup', name, fullNow, about]);
            expect(picture?.getAttribute('data-setup-picture')).toBe(key);
        },
    );

    it.each(PAGES)(
        'f019 AS1-3 $name has the same picture and both lines when empty',
        ({ name, about, full, empty, emptyNow }) => {
            const drawn = header(full).picture?.innerHTML;
            const { words, picture } = header(empty);

            expect(words).toEqual(['Setup', name, emptyNow, about]);
            expect(picture?.innerHTML).toBe(drawn);
            expect(drawn).toContain('<path');
        },
    );

    it('f019 AS1-2 says one as one', () => {
        expect(now(meters(1))).toBe('1 meter');
        expect(now(prices([item()]))).toBe('1 item · in PHP');
        expect(now(attendants([attendant()]))).toBe('1 attendant');
        expect(now(devices([phone()]))).toBe('1 device');
        expect(now(payments([method({ active: false })]))).toBe('1 way to pay');
    });

    it('f019 AS1-2 adds what asks for a look only when there is some', () => {
        expect(
            now(
                machines([
                    machine(),
                    machine({ id: 'm2', channel_id: null }),
                    machine({ id: 'm3', active: false, channel_id: null }),
                ]),
            ),
        ).toBe('2 in use · 1 without a meter');
        expect(
            now(attendants([attendant({ open_shift: true, enabled: false })])),
        ).toBe('1 attendant · 1 with a shift open');
        expect(
            now(
                devices([
                    phone({ online: true }),
                    phone({ id: 't2', revoked_ms: 1 }),
                ]),
            ),
        ).toBe('2 devices · 1 online');
        expect(now(meters(6, { password_needed: true }))).toBe(
            '6 meters · a password is needed',
        );
    });

    it('f019 AS1-2 is beside the page’s own tab', () => {
        render(devices([]));

        expect(
            screen
                .getByRole('navigation', { name: 'Setup' })
                .querySelector('[aria-current=page]')?.textContent,
        ).toBe('Devices');
    });

    it('f019 AS1-7 has a picture that a screen reader leaves out and that keeps still', () => {
        for (const { full } of PAGES) {
            const { picture } = header(full);

            expect(picture?.getAttribute('aria-hidden')).toBe('true');
            expect(picture?.outerHTML).not.toMatch(/animat|transition/);
        }
    });
});
