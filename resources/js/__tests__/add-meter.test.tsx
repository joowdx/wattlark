import {
    act,
    cleanup,
    fireEvent,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { FoundMeter } from '@/types';
import {
    answer,
    button,
    choices,
    choose,
    dialog,
    foundRow,
    metersPage,
    openLists,
    press,
    refuse,
    said,
    show,
    type,
} from './metersPage';
import type { MetersProps } from './metersPage';
import {
    account,
    channel,
    found,
    inShop,
    machine,
    meter,
    server,
    wideWindow,
} from './setupPages';

// Add meter, parts 1 and 2 (022 contracts/owner-web.md "Add meter").

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
    openLists();
    history.replaceState(null, '', '/shops/shop-1/meters');
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const MAC = 'AA:BB:CC:DD:EE:0';
const at = (n: number, more: Partial<FoundMeter> = {}) =>
    found({ mac: `${MAC}${n}`, ip: `192.168.1.2${n}`, ...more });
const ADDRESS = 'Not in the list? Type its IP address';
const address = () => screen.getByLabelText<HTMLInputElement>(ADDRESS);
const summary = () => screen.getByRole('status').textContent;
const listed = () => screen.queryByRole('list', { name: 'Meters that work' });

/** Opens Add meter, and the network has these. */
function scan(meters: FoundMeter[], props?: Partial<MetersProps>) {
    const drawn = show(props);
    press('Add meter');
    answer(meters);

    return drawn;
}
/** Goes on to the second part with a meter that was found. */
function add(meters: FoundMeter[], props?: Partial<MetersProps>) {
    const drawn = scan(meters, props);
    press(/^Add .+192\.168\.1\.21$/);

    return drawn;
}
function find(ip: string) {
    type(ADDRESS, ip);
    press('Find');
}

describe('looking for meters', () => {
    it('f019 AS3-1 the button opens the form, which looks at once', () => {
        show();
        press('Add meter');

        dialog('Add meter');
        expect(server.to).toBe('/shops/shop-1/scan');
        expect(server.sent).toEqual({});
        expect(summary()).toBe("Looking on the shop's network…");
        expect(document.activeElement).toBe(screen.getByRole('status'));
        expect(button('Scan again')).toBeNull();
    });

    it('f022 AS2-1 a link opens it too', () => {
        history.replaceState(null, '', '#add');
        show();

        expect(dialog('Add meter')).toBeTruthy();
        expect(location.hash).toBe('');
    });

    it('f022 AS2-1 asks for no MAC address, type or maker', () => {
        scan([at(1)]);

        expect(screen.getAllByRole('textbox')).toEqual([address()]);
        expect(screen.queryAllByRole('combobox')).toEqual([]);
    });

    it('f022 AS2-3 each meter found says what it is, and what can be done', () => {
        scan(
            [
                at(1, { name: 'Laundry left' }),
                at(2, { tried: false }),
                at(3, {
                    registered: { meter_id: 'd3', machines: ['Washer 1'] },
                }),
                at(4, { registered: { other_shop: true } }),
                at(5, { support: 'not_yet' }),
                at(6, { support: 'unknown', model: null, tried: false }),
            ],
            {
                meters: [
                    meter({
                        id: 'd3',
                        mac: `${MAC}3`,
                        channels: [channel({ machine_id: 'm1' })],
                    }),
                ],
                machines: [machine()],
            },
        );

        expect(summary()).toBe('6 meters found, 3 to add.');
        const first = foundRow(`${MAC}1`);

        for (const text of [
            'Tapo P110M',
            'Laundry left',
            '192.168.1.21',
            `${MAC}1`,
        ]) {
            expect(first.getByText(text)).toBeTruthy();
        }

        expect(first.getByRole('img', { name: 'Smart plug' })).toBeTruthy();
        expect(
            first.getByRole('button', { name: 'Add Tapo P110M, 192.168.1.21' })
                .textContent,
        ).toBe('Add');
        expect(first.queryByText('Not tried yet')).toBeNull();

        expect(foundRow(`${MAC}2`).getByText('Not tried yet')).toBeTruthy();
        expect(foundRow(`${MAC}2`).getByRole('button')).toBeTruthy();
        expect(foundRow(`${MAC}3`).getByText('Added')).toBeTruthy();
        expect(foundRow(`${MAC}3`).getByText('Washer 1')).toBeTruthy();
        expect(foundRow(`${MAC}4`).getByText('In another shop')).toBeTruthy();
        expect(foundRow(`${MAC}5`).getByText('Not supported yet')).toBeTruthy();
        expect(foundRow(`${MAC}6`).getByRole('button')).toBeTruthy();

        for (const n of [3, 4, 5]) {
            expect(foundRow(`${MAC}${n}`).queryByRole('button')).toBeNull();
        }
    });

    it('f022 AS2-10 nothing found: what to check, and Scan again', () => {
        scan([]);

        expect(summary()).toBe(
            "No meters found. Check that the meter is on and on the shop's network.",
        );
        press('Scan again');
        expect(server.sent).toEqual({});
        expect(summary()).toBe("Looking on the shop's network…");
        answer([at(1)]);
        expect(summary()).toBe('1 meter found, 1 to add.');
    });

    it('f019 AS3-3 a result that got lost, and a refused scan, are said on the form', () => {
        show();
        press('Add meter');
        act(() => server.save({}));
        expect(screen.getByRole('alert').textContent).toBe(
            'The result was lost. Scan again.',
        );

        press('Scan again');
        refuse({ _code: 'scan_running', _form: 'A scan is running.' });
        expect(screen.getByRole('alert').textContent).toContain(
            'A scan is running.',
        );
        expect(button('Scan again')).toBeTruthy();
    });
});

describe('while it looks', () => {
    /** What the server tells of the scan when it is asked. */
    function tells(progress: object | null) {
        vi.useFakeTimers();
        const ask = vi.fn(async (url: string) => ({
            ok: url !== '',
            json: async () => progress,
        }));
        vi.stubGlobal('fetch', ask);

        return ask;
    }
    const later = () => act(() => vi.advanceTimersByTimeAsync(600));
    const bar = () => screen.queryByRole('progressbar');
    /** False when the page asks to stay. */
    const leavesPage = () =>
        fireEvent(window, new Event('beforeunload', { cancelable: true }));
    const tryToClose = () => {
        press('Close');
        fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
    };
    afterEach(() => vi.useRealTimers());

    it('f022 AS2-18 a bar says which network it searches, until it is done', async () => {
        const ask = tells({ network: '172.27.50.x', done: 1, of: 3 });
        show();
        press('Add meter');
        expect(bar()?.getAttribute('aria-valuenow')).toBeNull();
        expect(said()).toContain('Finding your networks…');

        await later();
        expect(ask.mock.calls[0][0]).toBe('/shops/shop-1/scan');
        expect(said()).toContain('Searching 172.27.50.x (2 of 3 networks)');
        expect(bar()?.getAttribute('aria-valuenow')).toBe('25');

        answer([at(1)]);
        expect(bar()).toBeNull();
        const asked = ask.mock.calls.length;
        await later();
        expect(ask).toHaveBeenCalledTimes(asked);
    });

    it('f022 AS2-18 a server that does not say how far it is leaves the bar', async () => {
        tells(null);
        show();
        press('Add meter');
        await later();
        expect(bar()).toBeTruthy();
        expect(said()).toContain('Finding your networks…');
    });

    it('f022 AS2-19 the form cannot be closed, and the browser asks first', () => {
        show();
        press('Add meter');
        expect(button('Done')?.disabled).toBe(true);
        tryToClose();
        dialog('Add meter');
        expect(leavesPage()).toBe(false);

        answer([at(1)]);
        expect(leavesPage()).toBe(true);
        expect(button('Done')?.disabled).toBe(false);
    });

    it('f022 AS2-19 a scan that failed lets the owner go', () => {
        show();
        press('Add meter');
        refuse({ _code: 'scan_running', _form: 'A scan is running.' });
        expect(leavesPage()).toBe(true);
        expect(button('Done')?.disabled).toBe(false);
    });
});

describe('a network that the scan does not find by itself', () => {
    const NETWORK = 'First three numbers of the network';

    it('f022 AS2-17 is typed once, saved, and searched at once', () => {
        scan([]);
        press('Search another network');
        type(NETWORK, ' 10.20.5 ');
        press('Add and scan');
        expect(server.to).toBe('/shops/shop-1/networks');
        expect(server.sent).toEqual({ networks: ['10.20.5'] });

        act(() => server.save({}));
        expect(server.to).toBe('/shops/shop-1/scan');
        expect(server.sent).toEqual({});
        expect(screen.getByLabelText<HTMLInputElement>(NETWORK).value).toBe('');
    });

    it('f022 AS2-17 a mistake is said at the field and nothing is searched', () => {
        scan([]);
        press('Search another network');
        type(NETWORK, '8.8.8');
        press('Add and scan');
        refuse({ networks: 'Type the first three numbers.' });
        const field = screen.getByLabelText<HTMLInputElement>(NETWORK);
        expect(field.value).toBe('8.8.8');
        expect(field.getAttribute('aria-invalid')).toBe('true');
        expect(server.to).toBe('/shops/shop-1/networks');
    });

    it('f022 AS2-17 those added are listed, and can be removed', () => {
        scan([], { networks: ['10.20.5.x', '10.20.6.x'] });
        press('Search another network (2 added)');
        const added = screen.getByRole('list', { name: 'Networks you added' });
        expect(within(added).getAllByRole('listitem')).toHaveLength(2);
        press('Remove 10.20.5.x');
        expect(server.sent).toEqual({ networks: ['10.20.6.x'] });
    });
});

describe('a meter by its address', () => {
    it('f022 AS2-11 goes to the top of the list and has the focus', () => {
        scan([at(1), at(2)]);
        expect(screen.getByText("Shown in the maker's app.")).toBeTruthy();
        expect(button('Find')?.disabled).toBe(true);
        find(' 192.168.1.23 ');
        expect(server.sent).toEqual({ ip: '192.168.1.23' });
        answer([at(3)]);

        const macs = [...document.querySelectorAll<HTMLElement>('[data-mac]')];
        expect(macs.map((r) => r.dataset.mac)).toEqual(
            [3, 1, 2].map((n) => `${MAC}${n}`),
        );
        expect(document.activeElement).toBe(macs[0]);
        expect(summary()).toBe('3 meters found, 3 to add.');

        // One that is there already is not listed twice.
        find('192.168.1.22');
        answer([at(2)]);
        expect(document.querySelectorAll('[data-mac]')).toHaveLength(3);
        expect(document.activeElement).toBe(
            document.querySelector(`[data-mac="${MAC}2"]`),
        );
    });

    it.each([
        [
            'nothing_there',
            'Nothing answers at 192.168.1.50. Check that the meter is on and on the network.',
            false,
        ],
        [
            'not_a_meter',
            'Something answers at 192.168.1.50, but it is not a meter this program knows.',
            true,
        ],
        [
            'validation_failed',
            "Type an IP address of the shop's network, as 192.168.1.20.",
            false,
        ],
    ])('f022 AS2-12 %s is said at the field', (_code, ip, opens) => {
        scan([at(1)]);
        find('192.168.1.50');
        refuse({ _code, ip });

        expect(address().value).toBe('192.168.1.50');
        expect(address().getAttribute('aria-invalid')).toBe('true');
        expect(
            document.getElementById('meter-address-error')?.textContent,
        ).toBe(ip);
        expect(document.activeElement).toBe(address());
        expect(listed() !== null).toBe(opens);
        expect(document.querySelectorAll('[data-mac]')).toHaveLength(1);
    });

    it('f022 AS2-14 a meter that is not supported is listed, and those that are', () => {
        scan([]);
        expect(listed()).toBeNull();
        find('192.168.1.22');
        answer([at(2, { support: 'not_yet' })]);

        expect(foundRow(`${MAC}2`).getByText('Not supported yet')).toBeTruthy();
        expect(listed()).toBeTruthy();
    });

    it('f022 AS2-15 the meters that work are listed with those not tried', () => {
        scan([]);
        press('Which meters work?');

        expect(
            within(listed()!)
                .getAllByRole('listitem')
                .map((i) => i.textContent),
        ).toEqual(['Shelly Pro EMNot tried yet', 'Tapo P110M']);
        press('Which meters work?');
        expect(listed()).toBeNull();
    });
});

describe('signing in to a meter', () => {
    const liza = account();
    const ben = account({ id: 'a2', username: 'ben@example.com' });
    const shelly = account({ id: 'a3', maker: 'Shelly', username: 'x' });

    it('f022 AS2-4 a new account: its login and password, and the machine', () => {
        add([at(1)], { accounts: [shelly] });

        dialog('Tapo P110M');
        expect(screen.queryByLabelText('Account')).toBeNull();
        expect(said()).toContain('Those of the Tapo app.');
        expect(document.activeElement).toBe(screen.getByLabelText('Login'));
        type('Login', 'liza@example.com');
        type('Password', 'made-up');
        press('Add');
        expect(server.to).toBe('/shops/shop-1/meters');
        expect(server.sent).toEqual({
            mac: `${MAC}1`,
            ip: '192.168.1.21',
            username: 'liza@example.com',
            password: 'made-up',
            move: false,
        });
    });

    it('f022 AS2-4 saved accounts of the maker, one chosen, and Another account', () => {
        add([at(1)], { accounts: [shelly, liza, ben] });

        expect(screen.queryByLabelText('Password')).toBeNull();
        press('Add');
        expect(server.sent).toEqual({
            mac: `${MAC}1`,
            ip: '192.168.1.21',
            account_id: 'a1',
            move: false,
        });
        expect(choices('Account')).toEqual([
            'liza@example.com',
            'ben@example.com',
            'Another account',
        ]);
        cleanup();

        add([at(1)], { accounts: [liza] });
        choose('Account', 'Another account');
        expect(screen.getByLabelText('Login')).toBeTruthy();
        expect(screen.getByLabelText('Password')).toBeTruthy();
    });

    it('f022 AS2-5 an own password, or none', () => {
        const app = "the meter's page in the Shelly app";
        add([at(1, { sign_in: 'password', app })]);
        expect(screen.queryByLabelText('Login')).toBeNull();
        expect(said()).toContain(`The one you set in ${app}.`);
        type('Password', 'made-up');
        press('Add');
        expect(server.sent).toMatchObject({ password: 'made-up' });
        cleanup();

        add([at(1, { sign_in: 'none' })]);
        expect(said()).toContain('No sign-in needed');
        expect(screen.queryByLabelText('Password')).toBeNull();
        press('Add');
        expect(server.sent).toEqual({
            mac: `${MAC}1`,
            ip: '192.168.1.21',
            move: false,
        });
    });

    it('f022 AS2-6 the model may be known only after signing in', () => {
        add([at(1, { support: 'unknown', model: null, channels: null })]);

        dialog('Tapo');
        expect(said()).toContain('The model is shown after signing in.');
        expect(screen.queryByLabelText('Machine')).toBeNull();
    });

    it('f022 AS2-13 a refused saved password asks for a new one, for all its meters', () => {
        const props = {
            accounts: [liza],
            machines: [
                machine(),
                machine({ id: 'm2', name: 'Washer 2', channel_id: 'c2' }),
            ],
            meters: [2, 3].map((n) =>
                meter({
                    id: `d${n}`,
                    mac: `${MAC}${n}`,
                    channels: [
                        channel({ id: `c${n - 1}`, machine_id: `m${n - 1}` }),
                    ],
                }),
            ),
        };
        const password =
            'The saved password of liza@example.com was refused. Type the one you set in the Tapo app.';
        add([at(1)], props);
        press('Add');
        refuse({ _code: 'password_refused', password });

        dialog('Tapo P110M');
        expect(said()).toContain(password);
        expect(said()).toContain(
            'It also counts for 2 other meters: Washer 1, Washer 2.',
        );
        type('Password', 'made-up');
        press('Add');
        expect(server.sent).toMatchObject({
            account_id: 'a1',
            password: 'made-up',
        });
    });

    it('f022 AS2-13 the refusal of one account is not shown for another', () => {
        const refusal = 'The saved password was refused.';
        add([at(1)], { accounts: [liza] });
        press('Add');
        refuse({ _code: 'password_refused', password: refusal });
        expect(said()).toContain(refusal);
        choose('Account', 'Another account');

        expect(screen.getByLabelText('Login')).toBeTruthy();
        expect(said()).not.toContain(refusal);
    });

    it('f022 AS2-6 Enter in the form asks before it moves a machine', () => {
        add([at(1, { sign_in: 'password' })], {
            machines: [machine()],
            meters: [
                meter({
                    id: 'd2',
                    mac: `${MAC}2`,
                    channels: [channel({ machine_id: 'm1' })],
                }),
            ],
        });
        choose('Machine', 'Washer 1 · Tapo P110M');
        server.sent = {};
        act(() =>
            screen
                .getByLabelText<HTMLInputElement>('Password')
                .form!.requestSubmit(),
        );

        expect(server.sent).toEqual({});
        const ask = within(screen.getByRole('alertdialog'));
        act(() =>
            ask.getByRole('button', { name: 'Move the machine' }).click(),
        );
        expect(server.sent).toMatchObject({ machine_id: 'm1', move: true });
    });

    it('f022 AS2-6 the machine: none yet, then those without a meter, then the others', () => {
        const machines = [
            machine(),
            machine({ id: 'm2', name: 'Dryer 2', channel_id: null }),
            machine({ id: 'm3', name: 'Old', active: false, channel_id: null }),
        ];
        const meters = [
            meter({
                id: 'd2',
                mac: `${MAC}2`,
                channels: [channel({ machine_id: 'm1' })],
            }),
        ];
        add([at(1)], { accounts: [liza], machines, meters });

        expect(choices('Machine')).toEqual([
            'No machine yet',
            'Dryer 2',
            'Washer 1 · Tapo P110M',
        ]);
        cleanup();

        add([at(1)], { accounts: [liza], machines, meters });
        choose('Machine', 'Dryer 2');
        press('Add');
        expect(server.sent).toMatchObject({ machine_id: 'm2', move: false });

        // Taking one from its meter asks first.
        server.sent = {};
        choose('Machine', 'Washer 1 · Tapo P110M');
        press('Add');
        expect(server.sent).toEqual({});
        const ask = within(screen.getByRole('alertdialog'));
        expect(ask.getByText('Move Washer 1 to this meter?')).toBeTruthy();
        act(() =>
            ask.getByRole('button', { name: 'Move the machine' }).click(),
        );
        expect(server.sent).toMatchObject({ machine_id: 'm1', move: true });
    });

    it('f022 AS2-3 once added it is back in the list, as Added, with the focus', () => {
        const machines = [machine()];
        const { rerender } = add([at(2), at(1, { sign_in: 'none' })], {
            machines,
        });
        press('Add');
        // The page has the meter before the form hears that it is saved.
        rerender(
            metersPage({
                machines,
                meters: [meter({ channels: [channel({ machine_id: 'm1' })] })],
            }),
        );
        act(() => server.save({}));

        dialog('Add meter');
        expect(foundRow(`${MAC}1`).getByText('Added')).toBeTruthy();
        expect(foundRow(`${MAC}1`).getByText('Washer 1')).toBeTruthy();
        expect(summary()).toBe('2 meters found, 1 to add.');
        expect(document.activeElement).toBe(
            document.querySelector(`[data-mac="${MAC}1"]`),
        );
    });

    it('f019 AS3-2 the address stays when the owner comes back, its refusal does not', () => {
        scan([at(1)]);
        find('192.168.1.99');
        refuse({ ip: 'Nothing answers at this address.' });
        expect(said()).toContain('Nothing answers at this address.');
        press(/^Add .+192\.168\.1\.21$/);
        press('Back');

        expect(address().value).toBe('192.168.1.99');
        expect(said()).not.toContain('Nothing answers at this address.');
        expect(document.activeElement).toBe(
            document.querySelector(`[data-mac="${MAC}1"]`),
        );
    });

    it('f022 AS2-11 Scan again waits while an address is looked at', () => {
        scan([at(1)]);
        find('192.168.1.99');

        expect(button('Scan again')!.disabled).toBe(true);
        answer([]);
        expect(button('Scan again')!.disabled).toBe(false);
    });

    it('f022 AS2-6 the list has the model that signing in told', () => {
        const unknown = at(1, { support: 'unknown', model: null });
        scan([unknown], { meters: [meter({ mac: `${MAC}1` })] });

        expect(foundRow(`${MAC}1`).getByText('Tapo P110M')).toBeTruthy();
    });

    it('f022 AS2-3 Back is the list as it was, without looking again', () => {
        add([at(1), at(2)]);
        server.to = '';
        press('Back');

        dialog('Add meter');
        expect(document.querySelectorAll('[data-mac]')).toHaveLength(2);
        expect(server.to).toBe('');
    });
});
