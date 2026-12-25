import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import FormOverlay from '@/components/FormOverlay';
import FoundMeters from '@/components/FoundMeters';
import Meters from '@/pages/Meters';
import type { Account, FoundMeter, Machine, MeterRow } from '@/types';
import {
    account,
    inShop,
    machine,
    many,
    meter,
    server,
    wideWindow,
} from './setupPages';

// Setup › Meters (019 contracts/web-ui.md "The Meters page").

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
        <Meters
            meters={many(count, meter)}
            accounts={accounts}
            vendors={['tplink']}
            machines={[]}
            drivers={['tapo']}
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

describe('the accounts on Meters', () => {
    it('f019 AS2-1 there are seven tabs, and Accounts is not one', () => {
        show([liza]);

        const tabs = screen.getByRole('navigation', { name: 'Setup' });
        expect(
            within(tabs)
                .getAllByRole('link')
                .map((tab) => tab.textContent),
        ).toEqual([
            'Machines',
            'Meters',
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
                "The meters need the login of your Tapo app. Add it first, then the shop's meters can be found.",
            ),
        ).toBeTruthy();
        expect(
            screen.getAllByRole('button', { name: 'Add account' }),
        ).toHaveLength(1);
        expect(button('Scan the network')).toBeNull();
        expect(button('Add by hand')).toBeNull();
        expect(button('Add the meter')).toBeNull();
        expect(screen.queryAllByText(/AA:BB:CC:DD:EE:01/)).toHaveLength(count);
    };

    it('f019 AS2-2 without an account, the first step is to add one', () => {
        firstStepOnly(0);
    });

    it('f019 AS2-2 without an account, the meters there are stay listed', () => {
        firstStepOnly(2);
    });

    it('f019 AS2-3 each account has a row above the meters', () => {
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
        ).toEqual(['Accounts 2', 'Meters 2']);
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

        expect(
            screen.getByText('0 meters · a password is needed'),
        ).toBeTruthy();
    });

    it('f019 AS2-5 the button of an accepted account stays quiet', () => {
        show([liza, refused(ben)]);

        expect(accountRow('a1').leads).toBe(false);
        expect(accountRow('a2').leads).toBe(true);
    });
});

describe('finding and adding meters', () => {
    it('f019 AS3-1 both ways to add one are buttons, and the page has no field', () => {
        show([liza], 2);

        expect(button('Scan the network')?.className).toContain('bg-primary');
        expect(button('Add by hand')).toBeTruthy();
        expect(screen.queryAllByRole('textbox')).toEqual([]);
        expect(screen.queryAllByRole('combobox')).toEqual([]);
    });

    it('f019 AS3-1 a shop without meters is told how to add one', () => {
        show([liza]);

        expect(
            screen.getByText(
                'No meters yet. Scan the network to find them, or add one by its MAC address.',
            ),
        ).toBeTruthy();
        expect(button('Scan the network')).toBeTruthy();
        expect(button('Add by hand')).toBeTruthy();
    });

    it('f019 AS3-2 the scan asks for an address, and which account when there are two', () => {
        show([liza]);
        press('Scan the network');
        expect(screen.getByRole('dialog').textContent).toContain(
            'Leave empty to scan the whole shop network.',
        );
        expect(screen.getByLabelText('IP address (optional)')).toBeTruthy();
        expect(screen.queryByLabelText('Account')).toBeNull();
        cleanup();

        show([liza, ben]);
        press('Scan the network');
        expect(screen.getByLabelText('Account')).toBeTruthy();
    });

    it('f019 AS3-3 a result that got lost is said on the form, as it was', () => {
        show([liza]);
        press('Scan the network');
        const form = within(screen.getByRole('dialog'));
        const address = () =>
            form.getByLabelText<HTMLInputElement>('IP address (optional)');
        fireEvent.change(address(), { target: { value: '192.168.1.24' } });
        fireEvent.click(form.getByRole('button', { name: 'Scan the network' }));
        act(() => server.save({}));

        expect(form.getByRole('alert').textContent).toBe(
            'The result was lost. Scan again.',
        );
        expect(address().value).toBe('192.168.1.24');
    });

    it('f019 AS3-7 adding by hand says where the MAC address is', () => {
        show([liza]);
        press('Add by hand');

        const form = within(
            screen.getByRole('dialog', { name: 'Add a meter by hand' }),
        );

        for (const field of [
            'MAC address',
            'IP address (optional)',
            'Meter type',
            'Account',
            'Machine',
        ]) {
            expect(form.getByLabelText(field)).toBeTruthy();
        }

        expect(
            form.getByText('Printed on the meter and shown in the Tapo app.'),
        ).toBeTruthy();
        expect(
            form.getByRole('button', { name: 'Add the meter' }),
        ).toBeTruthy();
    });
});

describe('the meters a scan found', () => {
    const MAC = 'AA:BB:CC:DD:EE:0';
    const found = (n: number, more: Partial<FoundMeter> = {}): FoundMeter => ({
        mac: `${MAC}${n}`,
        ip: `192.168.1.2${n}`,
        model: 'P110M',
        driver: 'tapo',
        registered: false,
        ...more,
    });
    const washer = machine();
    const dryer = machine({ id: 'm2', name: 'Dryer 2', channel_id: null });
    const spare = machine({ id: 'm3', name: 'Dryer 3', channel_id: null });
    const onWasher = meter({ mac: `${MAC}1`, machine_id: 'm1' });

    const drawn = (
        metersFound: FoundMeter[],
        {
            meters = [],
            machines = [washer, dryer, spare],
            target = null,
        }: {
            meters?: MeterRow[];
            machines?: Machine[];
            target?: string | null;
        } = {},
    ) => (
        <FormOverlay title="Meters found" onClose={() => {}}>
            <FoundMeters
                shopId="shop-1"
                scan={{
                    at_ms: 1_700_000_000_000,
                    account_id: 'a1',
                    target,
                    found: metersFound,
                }}
                meters={meters}
                machines={machines}
                onAgain={() => {}}
            />
        </FormOverlay>
    );
    const list = (...given: Parameters<typeof drawn>) =>
        render(drawn(...given));
    const rowOf = (n: number) =>
        within(document.querySelector<HTMLElement>(`[data-mac$="0${n}"]`)!);
    /** The first line, which tells how the scan went. */
    const summary = () => screen.getByRole('status').textContent;
    const choices = (n: number) => {
        fireEvent.keyDown(rowOf(n).getByRole('combobox'), { key: 'ArrowDown' });

        return screen.getAllByRole('option').map((o) => o.textContent);
    };
    const choose = (name: string) =>
        fireEvent.keyDown(screen.getByRole('option', { name }), {
            key: 'Enter',
        });

    beforeEach(() => {
        Element.prototype.hasPointerCapture ??= () => false;
        Element.prototype.scrollIntoView ??= () => {};
    });

    it('f019 AS3-3 each meter found says whether it is registered, and where', () => {
        list([found(1), found(2), found(3), found(4)], {
            meters: [onWasher, meter({ id: 'd2', mac: `${MAC}2` })],
        });

        expect(summary()).toMatch(
            /^Whole network at .+ Asia\/Manila: 4 meters found, 2 to add\.$/,
        );
        expect(rowOf(1).getByText('Washer 1')).toBeTruthy();
        expect(rowOf(1).getByText('Registered')).toBeTruthy();
        expect(
            rowOf(1).getByText('P110M · 192.168.1.21 · AA:BB:CC:DD:EE:01'),
        ).toBeTruthy();
        expect(rowOf(1).queryByRole('button')).toBeNull();
        expect(rowOf(2).getByText('Not assigned')).toBeTruthy();
        expect(rowOf(3).getByText('Not registered')).toBeTruthy();
        expect(rowOf(3).getByText('New')).toBeTruthy();
        expect(
            rowOf(3).getByRole('button', { name: 'Add this meter' }),
        ).toBeTruthy();
    });

    it('f019 AS3-3 a meter of another shop is registered, without saying where', () => {
        list([found(1, { registered: true })], { target: '192.168.1.21' });

        expect(summary()).toMatch(/^192\.168\.1\.21 at .+: 1 meter found\.$/);
        expect(rowOf(1).getByText('Not assigned')).toBeTruthy();
        expect(rowOf(1).getByText('Registered')).toBeTruthy();
        expect(rowOf(1).queryByRole('button')).toBeNull();
    });

    it('f019 AS3-4 a machine chosen for one meter leaves the lists of the others', () => {
        list([found(1), found(2)]);

        expect(choices(1)).toEqual(['No machine yet', 'Dryer 2', 'Dryer 3']);
        choose('Dryer 2');
        expect(choices(2)).toEqual(['No machine yet', 'Dryer 3']);
        choose('No machine yet');
        expect(choices(1)).toEqual(['No machine yet', 'Dryer 2', 'Dryer 3']);
    });

    it('f019 AS3-4 a meter registered meanwhile says why it was not added', () => {
        const both = [found(1), found(2)];
        const { rerender } = list(both);
        fireEvent.click(rowOf(1).getByRole('button'));
        // The page comes with the refusal, and has the meter by then.
        rerender(drawn(both, { meters: [onWasher] }));
        act(() =>
            server.refuse({ _code: 'mac_taken', mac: 'Already registered.' }),
        );

        expect(rowOf(1).getByText('Registered')).toBeTruthy();
        expect(rowOf(1).getByRole('alert').textContent).toBe(
            'Already registered.',
        );
        expect(rowOf(2).queryByRole('alert')).toBeNull();
    });

    it('f019 AS3-5 nothing found: why, and what to do about it', () => {
        list([]);

        expect(screen.getByRole('dialog').textContent).toContain(
            'No meters found. A meter on another subnet does not hear a whole-network scan. Scan it by its IP address, shown in the router or the Tapo app.',
        );
        expect(button('Scan again')).toBeTruthy();
        expect(button('Done')).toBeTruthy();
    });

    it('f019 AS3-5 one missing: scan it by its address', () => {
        list([found(1), found(2)], { meters: [onWasher] });
        expect(
            screen.getByText('Missing a meter? Scan it by its IP address.'),
        ).toBeTruthy();
        cleanup();

        list([found(1)], { meters: [onWasher] });
        expect(
            screen.getByText(
                'Every meter found is registered. Missing a meter? Scan it by its IP address.',
            ),
        ).toBeTruthy();
    });

    it('f019 AS3-9 a type that is not supported has nothing to press', () => {
        list([found(1, { driver: null })]);

        expect(summary()).toMatch(/: 1 meter found\.$/);
        expect(rowOf(1).getByText('Not registered')).toBeTruthy();
        expect(
            rowOf(1).getByText('That meter type is not supported.'),
        ).toBeTruthy();
        expect(rowOf(1).queryByText('New')).toBeNull();
        expect(rowOf(1).queryByRole('button')).toBeNull();
        expect(rowOf(1).queryByRole('combobox')).toBeNull();
    });
});
