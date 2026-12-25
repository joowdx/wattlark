import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Plugs from '@/pages/Plugs';
import type { Account } from '@/types';
import { account, inShop, many, plug, wideWindow } from './setupPages';

// Setup › Plugs (019 contracts/web-ui.md "The Plugs page").

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const show = (accounts: Account[], count = 0) =>
    render(
        <Plugs
            devices={many(count, plug)}
            accounts={accounts}
            vendors={['tplink']}
            machines={[]}
            drivers={['tapo.p110m']}
            old={{}}
        />,
    );

const button = (name: string) => screen.queryByRole('button', { name });
const press = (name: string) =>
    fireEvent.click(screen.getByRole('button', { name }));
const rows = (part: string) =>
    within(screen.getByRole('region', { name: new RegExp(`^${part}`) }))
        .getAllByRole('listitem')
        .map((row) => row.id);

const liza = account();
const ben = account({ id: 'a2', username: 'ben@example.com' });
const refused = (of: Account): Account => ({ ...of, status: 'needs_password' });

describe('the accounts on Plugs', () => {
    it('f019 AS2-1 there are seven tabs, and Accounts is not one', () => {
        show([liza]);

        const tabs = screen.getByRole('navigation', { name: 'Setup' });
        expect(
            within(tabs)
                .getAllByRole('link')
                .map((tab) => tab.textContent),
        ).toEqual([
            'Machines',
            'Plugs',
            'Prices',
            'Payments',
            'Attendants',
            'Devices',
            'Shop',
        ]);
    });

    const firstStepOnly = (count: number) => {
        show([], count);

        expect(
            screen.getByText(
                "The plugs need the login of your Tapo app. Add it first, then the shop's plugs can be found.",
            ),
        ).toBeTruthy();
        expect(
            screen.getAllByRole('button', { name: 'Add account' }),
        ).toHaveLength(1);
        expect(button('Scan the network')).toBeNull();
        expect(button('Add by hand')).toBeNull();
        expect(button('Add the plug')).toBeNull();
        expect(screen.queryAllByText(/AA:BB:CC:DD:EE:01/)).toHaveLength(count);
    };

    it('f019 AS2-2 without an account, the first step is to add one', () => {
        firstStepOnly(0);
    });

    it('f019 AS2-2 without an account, the plugs there are stay listed', () => {
        firstStepOnly(2);
    });

    it('f019 AS2-3 each account has a row above the plugs', () => {
        show([liza, ben], 2);

        expect(rows('Accounts')).toEqual(['account-a1', 'account-a2']);
        const row = within(document.getElementById('account-a1')!);
        expect(row.getByText('liza@example.com')).toBeTruthy();
        expect(
            row.getByText(/TP-Link \(Tapo app\) · password set/),
        ).toBeTruthy();
        expect(row.getByText('OK')).toBeTruthy();
        expect(
            screen
                .getAllByRole('heading', { level: 2 })
                .slice(0, 2)
                .map((h) => h.textContent),
        ).toEqual(['Accounts 2', 'Plugs 2']);
    });

    it('f019 AS2-4 adding an account and a new password open over the page', () => {
        show([liza]);
        expect(screen.queryByLabelText('Password')).toBeNull();

        press('Add account');
        const add = within(screen.getByRole('dialog', { name: 'Add account' }));
        expect(add.getByLabelText('Password')).toBeTruthy();
        fireEvent.click(add.getByRole('button', { name: 'Cancel' }));

        press('New password');
        const fresh = screen.getByRole('dialog', {
            name: 'New password for liza@example.com',
        });
        expect(within(fresh).getByLabelText('Password')).toBeTruthy();
    });

    /** The row of an account: its words, and whether New password is the main button. */
    const accountRow = (id: string) => {
        const row = within(document.getElementById(`account-${id}`)!);
        const fresh = row.getByRole('button', { name: 'New password' });

        return { row, leads: fresh.classList.contains('bg-primary') };
    };

    it('f019 AS2-5 each refused account says so and leads with New password', () => {
        show([refused(liza), refused(ben)]);

        for (const { row, leads } of ['a1', 'a2'].map(accountRow)) {
            expect(row.getByText('Needs a password').className).toContain(
                'text-destructive',
            );
            expect(leads).toBe(true);
        }

        expect(screen.getByText('0 plugs · a password is needed')).toBeTruthy();
    });

    it('f019 AS2-5 the button of an accepted account stays quiet', () => {
        show([liza, refused(ben)]);

        expect(accountRow('a1').leads).toBe(false);
        expect(accountRow('a2').leads).toBe(true);
    });
});
