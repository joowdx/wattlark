import {
    act,
    cleanup,
    fireEvent,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { MeterRow } from '@/types';
import {
    button,
    dialog,
    press,
    reads,
    refuse,
    said,
    show,
    type,
} from './metersPage';
import {
    account,
    channel,
    IN_SOCKET,
    inShop,
    machine,
    meter,
    server,
    wideWindow,
} from './setupPages';

// Setup › Meters and the details of a meter (022 contracts/owner-web.md).

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
    history.replaceState(null, '', '/shops/shop-1/meters');
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const washer = machine();
const second = machine({ id: 'm2', name: 'Washer 2', channel_id: 'c2' });
const onWasher = meter({ channels: [channel({ machine_id: 'm1' })] });
const other = (n: number, more: Partial<MeterRow> = {}) =>
    meter({
        id: `d${n}`,
        mac: `AA:BB:CC:DD:EE:0${n}`,
        channels: [channel({ id: `c${n}`, machine_id: `m${n}` })],
        ...more,
    });
/** Protected by a password of its own. */
const own = (more: Partial<MeterRow> = {}) =>
    meter({
        maker: 'Shelly',
        model: 'Plus 1PM',
        kind: 'wired',
        app: "the meter's page in the Shelly app",
        sign_in: 'password',
        account_id: null,
        ...more,
    });

const row = (id = 'd1') => document.getElementById(`meter-${id}`)!;
const openRow = (id = 'd1') =>
    fireEvent.click(within(row(id)).getByRole('button'));

describe('Meters', () => {
    it('f019 AS2-1 there are eight tabs, and Accounts is not one', () => {
        show();

        expect(
            within(screen.getByRole('navigation', { name: 'Setup' }))
                .getAllByRole('link')
                .map((tab) => tab.textContent),
        ).toEqual([
            'Machines',
            'Meters',
            'Prices',
            'Queues',
            'Payments',
            'Attendants',
            'Devices',
            'Shop',
        ]);
    });

    it('f022 AS1-2 lists the meters as sent, by their machines, with no list of accounts', () => {
        show({
            meters: [
                onWasher,
                other(2, { name: 'Back room', channels: [channel()] }),
                other(3, { channels: [channel({ id: 'c3' })] }),
            ],
            accounts: [account()],
            machines: [washer],
        });

        const rows = [
            ...document.querySelectorAll<HTMLElement>('[data-meter]'),
        ];
        expect(rows.map((r) => r.id)).toEqual([
            'meter-d1',
            'meter-d2',
            'meter-d3',
        ]);
        expect(rows[0].textContent).toContain('Washer 1');
        expect(rows[1].textContent).toContain('Back room');
        expect(rows[2].textContent).toContain('No machine');

        for (const r of rows) {
            expect(r.textContent).toContain('Tapo P110M');
            expect(r.textContent).toContain('Recording');
            expect(r.textContent).not.toContain('Channel');
            expect(within(r).getAllByRole('button')).toHaveLength(1);
        }

        expect(document.body.textContent).not.toContain('liza@example.com');
        expect(document.body.textContent).not.toContain('Accounts');
        expect(screen.getByText('3 meters')).toBeTruthy();
    });

    it('f022 AS1-2 only a meter without a machine shows its power', () => {
        const last_reading = reads(412);
        show({
            meters: [
                meter({
                    channels: [channel({ machine_id: 'm1', last_reading })],
                }),
                other(2, { channels: [channel({ id: 'c2', last_reading })] }),
            ],
            machines: [washer],
        });

        expect(row('d1').textContent).not.toContain('412 W');
        expect(row('d2').textContent).toContain('412 W');
    });

    it.each([
        [IN_SOCKET, 'Smart plug'],
        ['wired', 'Wired in'],
        ['clamp', 'Clamp'],
    ])('f022 AS1-2 the picture of kind %s is read out as %s', (kind, name) => {
        show({ meters: [meter({ kind })] });

        expect(within(row()).getByRole('img', { name })).toBeTruthy();
    });

    it('f019 AS2-2 one button adds a meter, also where there is none yet', () => {
        show();

        expect(
            screen.getByText(
                "No meters yet. Add one, and it is found on the shop's network.",
            ),
        ).toBeTruthy();
        expect(screen.getAllByRole('button', { name: /add/i })).toHaveLength(1);
        cleanup();

        show({ meters: [onWasher] });
        expect(screen.getAllByRole('button', { name: /add/i })).toHaveLength(1);
        expect(button('Add meter')).toBeTruthy();
        expect(screen.queryAllByRole('textbox')).toEqual([]);
    });

    it('f019 AS2-5 the header says when a password is needed', () => {
        show({ meters: [onWasher, other(2, { password_needed: true })] });

        expect(
            screen.getByText('2 meters · a password is needed'),
        ).toBeTruthy();
    });
});

describe('the details of a meter', () => {
    it('f022 AS1-3 a row opens them, and Done goes back', () => {
        show({
            meters: [
                meter({
                    channels: [
                        channel({ machine_id: 'm1', last_reading: reads(412) }),
                    ],
                }),
            ],
            accounts: [account()],
            machines: [washer],
        });
        openRow();

        const details = within(dialog('Tapo P110M'));
        const part = details.getByRole('region', { name: 'Machine' });
        expect(details.getByText('Recording')).toBeTruthy();
        expect(part.textContent).toContain('Washer 1');
        expect(part.textContent).toContain('412 W');
        expect(
            within(part).getByRole('button', { name: 'Change' }),
        ).toBeTruthy();
        expect(said()).toContain('IP address192.168.1.21');
        expect(said()).toContain('MAC addressAA:BB:CC:DD:EE:01');
        expect(said()).not.toContain('Channel');

        press('Done');
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('f022 AS1-3 a link opens the details once, and leaves the address', () => {
        history.replaceState(null, '', '#meter-d1');
        show({ meters: [onWasher] });

        expect(dialog('Tapo P110M')).toBeTruthy();
        expect(location.hash).toBe('');
    });

    it('f022 AS1-3 a link to a meter that is not there opens nothing', () => {
        history.replaceState(null, '', '#meter-gone');
        show({ meters: [onWasher] });

        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('f022 AS1-4 an account: its login, maker, date and how many others use it', () => {
        const signIn = (count: number) => {
            show({
                meters: [onWasher, other(2), other(3)].slice(0, count),
                accounts: [account()],
            });
            openRow();
            const text = said();
            cleanup();

            return text;
        };

        expect(signIn(3)).toContain('liza@example.com · Tapo');
        expect(signIn(3)).toContain('Password set on 15 Nov 2023');
        expect(signIn(3)).toContain('2 other meters use it');
        expect(signIn(2)).toContain('1 other meter uses it');
        expect(signIn(1)).toContain('No other meter uses it');
    });

    it.each<[string, Partial<MeterRow>, string, boolean]>([
        ['an own password', {}, 'Password set on 15 Nov 2023', true],
        [
            'a password it lacks',
            { password_set_ms: null, password_needed: true },
            'A password is needed',
            true,
        ],
        [
            'an open meter that switches',
            { open: true, password_set_ms: null },
            'No password set. Anyone on this network can switch this meter.',
            true,
        ],
        [
            'an open meter that does not',
            { open: true, password_set_ms: null, has_switch: false },
            'No password set. Anyone on this network can change its settings.',
            true,
        ],
        [
            'a meter without a sign-in',
            { sign_in: 'none', password_set_ms: null },
            'No sign-in needed',
            false,
        ],
    ])('f022 AS1-4 %s', (_, more, text, renews) => {
        show({ meters: [own(more)] });
        openRow();

        expect(said()).toContain(text);
        expect(button('New password') !== null).toBe(renews);
    });

    it('f022 AS1-3 Disable names the machines that stop, and Enable needs no question', () => {
        show({
            meters: [
                meter({
                    channels: [
                        channel({ machine_id: 'm1' }),
                        channel({ id: 'c2', number: 2, machine_id: 'm2' }),
                    ],
                }),
            ],
            machines: [washer, second],
        });
        openRow();
        press('Disable');
        const ask = within(screen.getByRole('alertdialog'));
        expect(ask.getByText('Stop reading this meter?')).toBeTruthy();
        expect(
            ask.getByText(
                'Washer 1 and Washer 2 will not be counted until you enable it again.',
            ),
        ).toBeTruthy();
        fireEvent.click(ask.getByRole('button', { name: 'Disable' }));
        expect(server.to).toBe('/meters/d1/disable');
        cleanup();

        show({ meters: [meter({ enabled: false, state: 'disabled' })] });
        openRow();
        expect(button('Disable')).toBeNull();
        press('Enable');
        expect(server.to).toBe('/meters/d1/enable');
        refuse({ _code: 'conflict', _form: 'Try again.' });
        expect(screen.getByRole('alert').textContent).toContain('Try again.');
    });
});

describe('a new password', () => {
    const accountMeters = {
        meters: [onWasher, other(2)],
        accounts: [account()],
        machines: [washer, second],
    };

    it('f022 AS1-5 of an account: for all its meters, by their machines', () => {
        show(accountMeters);
        openRow();
        press('New password');

        dialog('New password for liza@example.com');
        expect(said()).toContain(
            'This account opens 2 meters: Washer 1, Washer 2.',
        );
        type('Password', 'made-up');
        press('Save the password');
        expect(server.to).toBe('/accounts/a1/password');
        expect(server.sent).toEqual({ password: 'made-up' });

        act(() => server.save({ success: 'Password saved.' }));
        expect(dialog('Tapo P110M')).toBeTruthy();
    });

    it('f022 AS1-5 of one meter: for it alone, and where it is set', () => {
        show({ meters: [own()] });
        openRow();
        press('New password');

        dialog('New password for Shelly Plus 1PM');
        expect(said()).toContain(
            "The one you set in the meter's page in the Shelly app. It is for this meter only.",
        );
        type('Password', 'made-up');
        press('Save the password');
        expect(server.to).toBe('/meters/d1/password');
        expect(server.sent).toEqual({ password: 'made-up' });
    });

    it.each([
        'The meter refused this password.',
        'Too many wrong passwords. The meter is locked for a while. Try again in 4 minutes.',
    ])('f022 AS1-5 a refusal is at the field: %s', (password) => {
        show({ meters: [own()] });
        openRow();
        press('New password');
        type('Password', 'made-up');
        press('Save the password');
        refuse({ password });

        const field = screen.getByLabelText('Password');
        expect(field.getAttribute('aria-invalid')).toBe('true');
        expect(
            document.getElementById('meter-password-error')?.textContent,
        ).toBe(password);
    });

    it('f022 AS1-5 a link opens it with the focus in the field', async () => {
        history.replaceState(null, '', '#password-d1');
        show(accountMeters);

        dialog('New password for liza@example.com');
        await vi.waitFor(() =>
            expect(document.activeElement).toBe(
                screen.getByLabelText('Password'),
            ),
        );
        press('Back');
        expect(dialog('Tapo P110M')).toBeTruthy();
    });

    it('f022 AS1-5 a link to the password of a meter that has none opens its details', () => {
        history.replaceState(null, '', '#password-d1');
        show({ meters: [own({ sign_in: 'none' })] });

        expect(dialog('Shelly Plus 1PM')).toBeTruthy();
        expect(screen.queryByLabelText('Password')).toBeNull();
    });
});
