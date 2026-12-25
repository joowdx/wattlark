import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ReactElement } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import MeterAccounts from '@/components/MeterAccounts';
import Attendants from '@/pages/Attendants';
import Catalogue from '@/pages/Catalogue';
import PaymentMethods from '@/pages/PaymentMethods/Index';
import Phones from '@/pages/Phones';
import Meters from '@/pages/Meters';
import ShopsSettings from '@/pages/Shops/Settings';
import {
    account,
    attendant,
    inShop,
    item,
    method,
    phone,
    wideWindow,
} from './setupPages';

// What the headers of Setup used to explain is said where it is needed (019 contracts/web-ui.md
// "Explanations that leave the headers").

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

/** The form that a button of the page opens. */
function opened(page: ReactElement, button: string | RegExp) {
    render(page);
    fireEvent.click(screen.getByRole('button', { name: button }));

    return screen.getByRole('dialog');
}

/** What is said under the first field with this label. */
const hintOf = (label: string) =>
    screen
        .getAllByLabelText(label)[0]
        .getAttribute('aria-describedby')
        ?.split(' ')
        .map((id) => document.getElementById(id)?.textContent)
        .join(' ');

const prices = (
    <Catalogue
        items={[item()]}
        kinds={['washer']}
        pictures={{ icons: { service: [], product: [] }, colours: [] }}
        suggested_colour={0}
    />
);
const accounts = (
    <MeterAccounts
        shopId="shop-1"
        accounts={[account()]}
        vendors={['tplink']}
    />
);
const attendants = (
    <Attendants
        attendants={[attendant(), attendant({ id: 'u2', enabled: false })]}
    />
);
const devices = (
    <Phones
        phones={[phone(), phone({ id: 't2', revoked_ms: 1_700_000_000_000 })]}
        fingerprint="abcd"
    />
);

describe('what the headers used to explain', () => {
    it('f019 AS1-6 a new price: in Edit item', () => {
        expect(opened(prices, 'Edit Wash').textContent).toContain(
            'A new price applies to sales from then on; past sales keep theirs.',
        );
        cleanup();
        expect(opened(prices, 'Add item').textContent).not.toContain(
            'A new price',
        );
    });

    it('f019 AS1-6 a changed method: in its form', () => {
        const page = <PaymentMethods methods={[method()]} />;

        expect(opened(page, /^Edit/).textContent).toContain(
            'A change applies to sales from then on; past sales keep what they were made with.',
        );
    });

    it('f019 AS1-6 the account’s password: in both its forms', () => {
        opened(accounts, 'Add account');
        expect(hintOf('Password')).toContain(
            'It is kept sealed and never shown.',
        );
        cleanup();
        opened(accounts, /^New password/);
        expect(hintOf('Password')).toContain(
            'It is kept sealed and never shown.',
        );
    });

    it('f019 AS1-6 what an attendant sees: in Add attendant', () => {
        opened(attendants, 'Add attendant');
        expect(hintOf('Username')).toBe(
            "What they type to sign in. They see only this shop's counter and their own shifts.",
        );
    });

    it('f019 AS1-6 the enrolment code: in Enrol a device', () => {
        opened(devices, 'Enrol a device');
        expect(hintOf('Device name')).toContain(
            'Each device is enrolled once with a code you show here.',
        );
    });

    it('f019 AS1-6 what a scan reads: in the scan form', () => {
        opened(
            <Meters
                meters={[]}
                accounts={[account()]}
                vendors={['tplink']}
                machines={[]}
                drivers={[]}
            />,
            'Scan the network',
        );
        expect(hintOf('IP address (optional)')).toContain(
            'Scanning reads the shop network only.',
        );
    });

    it('f019 AS1-6 the change history: beside Save on Shop', () => {
        render(
            <ShopsSettings
                time_zones={['Asia/Manila']}
                old={{}}
                currency_locked
                icon_limit={{ bytes: 10, message: 'Too large.' }}
            />,
        );
        const save = screen.getByRole('button', { name: 'Save the settings' });

        expect(save.parentElement?.textContent).toContain(
            'Changes are kept in the change history.',
        );
        expect(save.parentElement?.tagName).not.toBe('FORM');
    });

    it('f019 AS1-6 a disabled attendant and a revoked device say so in their rows', () => {
        render(attendants);
        const disabled = screen.getAllByRole('listitem')[1];
        expect(disabled.textContent).toMatch(/disabled/i);
        cleanup();
        render(devices);
        const revoked = screen.getAllByRole('listitem')[1];
        expect(revoked.textContent).toMatch(/revoked/i);
    });
});
