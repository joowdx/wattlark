import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { MachineChannel } from '@/components/MachineForm';
import Machines from '@/pages/Machines';
import Status from '@/pages/Status';
import type { MeterRow } from '@/types';
import type { StatusMachine, StatusMeter } from '@/types/status';
import {
    answer,
    choices,
    choose,
    dialog,
    foundRow,
    metersPage,
    openLists,
    press,
    reads,
    refuse,
    said,
    show,
} from './metersPage';
import {
    channel,
    found,
    inShop,
    machine,
    meter,
    server,
    wideWindow,
} from './setupPages';

// Meters with several channels (022 contracts/owner-web.md "Several channels", "Machines", "Status").

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
    openLists();
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const proEm = (more: Partial<MeterRow> = {}) =>
    meter({
        maker: 'Shelly',
        model: 'Pro EM',
        kind: 'clamp',
        sign_in: 'none',
        account_id: null,
        channels: [
            channel({ last_reading: reads(412) }),
            channel({ id: 'c2', number: 2, last_reading: reads(3) }),
        ],
        ...more,
    });
const washer = machine({ channel_id: null });
const dryer = machine({ id: 'm2', name: 'Dryer 2', channel_id: null });
const machines = [washer, dryer];
const region = (name: string) => screen.getByRole('region', { name });
const openDetails = () =>
    fireEvent.click(
        within(document.getElementById('meter-d1')!).getByRole('button'),
    );

describe('the channels of a new meter', () => {
    /** Adds a meter with two channels. */
    function added(channels: number | null = 2) {
        const drawn = show({ machines });
        press('Add meter');
        answer([
            found({
                maker: 'Shelly',
                model: 'Pro EM',
                sign_in: 'none',
                channels,
            }),
        ]);
        press(/^Add Shelly/);
        expect(screen.queryByLabelText('Machine')).toBeNull();
        press('Add');
        drawn.rerender(metersPage({ machines, meters: [proEm()] }));
        act(() => server.save({}));
    }

    it.each([2, null])(
        'f022 AS4-1 asks which machine is on which, with the power now (%s known before)',
        (channels) => {
            added(channels);

            dialog('Which machine is on which channel?');
            expect(said()).toContain(
                'Turn a machine on to see which one it is.',
            );
            expect(said()).toContain('412 W');
            expect(said()).toContain('3 W');
            expect(document.activeElement).toBe(
                screen.getByLabelText('Channel 1'),
            );
            choose('Channel 2', 'Washer 1');
            expect(choices('Channel 1')).toEqual(['Free', 'Dryer 2']);
        },
    );

    it('f022 AS4-1 Done sends every channel, and goes back to the list', () => {
        added();
        choose('Channel 2', 'Washer 1');
        press('Done');

        expect(server.to).toBe('/meters/d1/channels');
        expect(server.sent).toEqual({
            channels: [
                { id: 'c1', machine_id: null },
                { id: 'c2', machine_id: 'm1' },
            ],
            move: false,
        });
        refuse({ 'channels.1.machine_id': 'It has a meter by now.' });
        expect(
            screen.getByLabelText('Channel 2').getAttribute('aria-invalid'),
        ).toBe('true');
        act(() => server.save({}));
        dialog('Add meter');
        expect(foundRow('AA:BB:CC:DD:EE:01').getByText('Added')).toBeTruthy();
    });

    it('f022 AS4-1 Later leaves them free', () => {
        added();
        server.to = '';
        press('Later');

        dialog('Add meter');
        expect(server.to).toBe('');
    });
});

describe('the channels in the details', () => {
    it('f022 AS4-4 each has its machine, its power now and Change', () => {
        show({
            machines: [machine(), dryer],
            meters: [
                proEm({
                    channels: [
                        channel({ machine_id: 'm1', last_reading: reads(412) }),
                        channel({ id: 'c2', number: 2, reversed: true }),
                    ],
                }),
            ],
        });
        openDetails();

        expect(region('Channel 1').textContent).toContain('Washer 1');
        expect(region('Channel 1').textContent).toContain('412 W');
        expect(region('Channel 2').textContent).toContain('Free');
        expect(region('Channel 2').textContent).toContain('No reading');
        const wrong =
            'This clamp is the wrong way round. Machines are still counted.';
        expect(region('Channel 1').textContent).not.toContain(wrong);
        expect(region('Channel 2').textContent).toContain(wrong);

        press('Change Channel 2');
        expect(choices('Machine')).toEqual([
            'Free',
            'Dryer 2',
            'Washer 1 · Shelly Pro EM · Channel 1',
        ]);
    });

    it('f022 AS4-4 a machine moves from one channel to another only after a question', () => {
        show({
            machines: [machine()],
            meters: [
                proEm({
                    channels: [
                        channel({ machine_id: 'm1' }),
                        channel({ id: 'c2', number: 2 }),
                    ],
                }),
            ],
        });
        openDetails();
        press('Change Channel 2');
        choose('Machine', 'Washer 1 · Shelly Pro EM · Channel 1');
        press('Save');
        const ask = within(screen.getByRole('alertdialog'));
        expect(ask.getByText('Move Washer 1 to Channel 2?')).toBeTruthy();
        expect(
            ask.getByText(/Washer 1 is on Shelly Pro EM · Channel 1 now\./),
        ).toBeTruthy();
        act(() =>
            ask.getByRole('button', { name: 'Move the machine' }).click(),
        );

        expect(server.to).toBe('/meters/d1/channels');
        expect(server.sent).toEqual({
            channels: [{ id: 'c2', machine_id: 'm1' }],
            move: true,
        });
    });

    it('f022 AS4-4 says which machine comes off when another takes its channel', () => {
        const taken =
            'Washer 1 comes off and is not counted until it has a meter.';
        show({
            machines: [
                machine(),
                machine({ id: 'm2', name: 'Dryer 1', channel_id: null }),
            ],
            meters: [proEm({ channels: [channel({ machine_id: 'm1' })] })],
        });
        openDetails();
        press('Change');
        expect(said()).not.toContain(taken);
        choose('Machine', 'Dryer 1');

        expect(said()).toContain(taken);
    });

    it('f022 AS4-5 a meter with one channel names none, and can be left without a machine', () => {
        show({
            machines: [machine()],
            meters: [meter({ channels: [channel({ machine_id: 'm1' })] })],
        });
        openDetails();
        press('Change');
        choose('Machine', 'No machine');
        press('Save');

        expect(server.sent).toEqual({
            channels: [{ id: 'c1', machine_id: null }],
            move: false,
        });
        expect(said()).not.toContain('Channel');
    });
});

describe('the channels on Machines', () => {
    const of = (more: Partial<MachineChannel>): MachineChannel => ({
        channel_id: 'c1',
        channel: 1,
        channels: 1,
        mac: 'AA:BB:CC:DD:EE:01',
        maker: 'Tapo',
        model: 'P110M',
        power_w: 0,
        enabled: true,
        machine_id: null,
        ...more,
    });
    const em = { maker: 'Shelly', model: 'Pro EM', channels: 2 };

    it('f022 AS4-6 the free ones first, with their power, a number only where there are several', () => {
        render(
            <Machines
                machines={[
                    machine({ channel_id: 'c2' }),
                    machine({ id: 'm2', name: 'Dryer 2', channel_id: null }),
                ]}
                meters={[
                    of({
                        ...em,
                        channel_id: 'c2',
                        machine_id: 'm1',
                        power_w: 3,
                    }),
                    of({}),
                    of({
                        ...em,
                        channel_id: 'c3',
                        channel: 2,
                        power_w: 412,
                    }),
                ]}
                kinds={['washer', 'dryer']}
                profiles={[]}
            />,
        );
        expect(document.body.textContent).toContain('Has a meter');
        expect(document.body.textContent).toContain(
            'Shelly Pro EM · Channel 1',
        );
        press('Edit Dryer 2');

        expect(choices('Meter').slice(1)).toEqual([
            'Tapo P110M · 0 W',
            'Shelly Pro EM · Channel 2 · 412 W',
            'Shelly Pro EM · Channel 1 · 3 W · Washer 1',
        ]);
    });
});

describe('the channels on Status', () => {
    const on = (more: Partial<StatusMeter> = {}): StatusMeter => ({
        id: 'd1',
        channel_id: 'c1',
        channel: 1,
        channels: 2,
        mac: 'AA:BB:CC:DD:EE:01',
        maker: 'Shelly',
        model: 'Pro EM',
        kind: 'clamp',
        name: null,
        ip: null,
        enabled: true,
        account: null,
        state: 'gap',
        gap_cause: null,
        since_ms: 0,
        last_reading: null,
        strip: [],
        ...more,
    });
    const stopped = (
        n: number,
        cause: string,
        more: Partial<StatusMeter> = {},
    ): StatusMachine => ({
        id: `m${n}`,
        name: `Washer ${n}`,
        kind: 'washer',
        meter: on({
            channel_id: `c${n}`,
            channel: n,
            gap_cause: cause,
            ...more,
        }),
        cycle: null,
        cycles_today: 0,
        load: null,
        status: {
            code: 'offline',
            cause,
            since_ms: 0,
            ...(cause === 'auth_failed' && {
                next: { href: '/shops/shop-1/meters#password-d1' },
            }),
        },
    });
    const open = (stoppedOnes: StatusMachine[], free: StatusMeter[] = []) =>
        render(
            <Status
                machines={stoppedOnes}
                unassigned={free}
                server_now_ms={1_800_000_000_000}
                threshold_ms={10_000}
            />,
        );
    const rowsOf = (title: string) => [
        ...screen
            .getByRole('heading', { name: title })
            .closest('section')!
            .querySelectorAll<HTMLElement>(':scope > ul > li'),
    ];

    it('f022 AS4-7 a meter that stops several machines is one row with all names', () => {
        open([stopped(1, 'auth_failed'), stopped(2, 'auth_failed')]);
        const [row, ...others] = rowsOf('Needs a look');

        expect(others).toEqual([]);
        expect(row.textContent).toContain('Washer 1');
        expect(row.textContent).toContain('Washer 2');
        expect(row.textContent).toContain(
            'Shelly Pro EM refused its password.',
        );
        expect(
            within(row)
                .getByRole('link', { name: 'New password' })
                .getAttribute('href'),
        ).toBe('/shops/shop-1/meters#password-d1');
        expect(document.querySelectorAll('#meter-d1')).toHaveLength(1);
    });

    it('f022 AS4-7 a silent channel names its machines, each meter in its own row, without a button', () => {
        open([
            stopped(1, 'meter_error'),
            stopped(2, 'meter_error'),
            stopped(3, 'meter_error', { id: 'd3', channels: 1 }),
        ]);
        const rows = rowsOf('Needs a look');

        expect(rows).toHaveLength(2);
        expect(rows[0].textContent).toContain(
            'This meter answers, but tells nothing for Washer 1 and Washer 2. Check its clamp or wire.',
        );
        expect(rows[1].textContent).toContain('tells nothing for Washer 3.');
        expect(rows[0].querySelector('[data-slot=button]')).toBeNull();
    });

    it('f022 AS4-6 a free channel of a meter in use can be fitted, but its meter is not without a machine', () => {
        const bare: StatusMachine = {
            ...stopped(5, ''),
            meter: null,
            status: { code: 'no_meter', since_ms: 0 },
        };
        open(
            [stopped(1, 'meter_unreachable'), bare],
            [
                on({ channel_id: 'c2', channel: 2 }),
                on({ id: 'd9', channel_id: 'c8', channel: 1 }),
                on({ id: 'd9', channel_id: 'c9', channel: 2 }),
            ],
        );

        const [free, ...others] = rowsOf('Meters without a machine');
        expect(others).toEqual([]);
        expect(free.id).toBe('meter-d9');
        expect(free.textContent).toContain('Channel 1 · ');
        expect(free.textContent).toContain('Channel 2 · ');

        press('Add a meter');
        dialog('Fit a meter');
        expect(choices('Meter').map((label) => label?.split(' · ')[1])).toEqual(
            ['Channel 2', 'Channel 1', 'Channel 2'],
        );
    });
});
