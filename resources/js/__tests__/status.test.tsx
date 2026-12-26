import { act, cleanup, render, screen, within } from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FakeEventSource } from '@/__tests__/fakeEventSource';
import { IN_SOCKET } from '@/__tests__/setupPages';
import CycleHistory from '@/components/CycleHistory';
import { LiveShopProvider } from '@/hooks/useLiveShop';
import { needsLook } from '@/lib/fixes';
import { profileLabel } from '@/lib/profiles';
import { machineReadings } from '@/lib/routes';
import Status from '@/pages/Status';
import type { Cycle, MachineStatus, ProfileOption } from '@/types';
import type { StatusMeter, StatusMachine } from '@/types/status';

// 011 AS3-1: Status starts with the machines that are running, then the ones that are ready, then
// the ones that need a look with what is wrong and what to do.

const { CAUSES, CYCLES, reload } = vi.hoisted(() => ({
    reload: vi.fn(),
    CAUSES: {
        auth_failed: 'Meter refused the account password',
        meter_error: 'Meter answered with an error',
        meter_restarted: 'Meter restarted',
        meter_unreachable: 'Meter not answering on the network',
        router_unreachable: 'Server cannot reach the router',
        server_offline: 'Server lost its network',
        server_stopped: 'Server was stopped',
    },
    CYCLES: {
        incomplete: 'Incomplete',
        stopped_midway: 'Stopped before the final spin',
        spans_gap: 'Metering gap during the cycle',
        boundary_uncertain: 'Boundary with the next cycle unclear',
        profile_not_validated: 'General profile, not checked on this machine',
    },
}));

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        props: {
            currentShop: { id: '4', name: 'Main St', time_zone: 'UTC' },
            labels: {
                causes: CAUSES,
                cycles: CYCLES,
                kinds: {},
                states: {
                    recording: 'Online',
                    gap: 'Offline',
                    relay_off: 'Switched off',
                    disabled: 'Disabled',
                },
                statuses: {
                    running: 'Running',
                    finished: 'Finished',
                    idle: 'Idle',
                    offline: 'Offline',
                    no_meter: 'No meter',
                    no_reading: 'No reading',
                    connecting: 'Connecting',
                },
            },
        },
    }),
    Head: () => null,
    Link: ({ children, ...link }: ComponentProps<'a'>) => (
        <a {...link}>{children}</a>
    ),
    router: { reload },
}));

const NOW = Date.UTC(2026, 11, 24, 6, 0, 0);
const MIN = 60_000;

beforeEach(() => {
    FakeEventSource.all = [];
    vi.useFakeTimers({ now: NOW });
    vi.stubGlobal('EventSource', FakeEventSource);
});

afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.unstubAllGlobals();
});

const LIZA = { id: 'a-liza', login: 'liza@example.com' };
const MARK = { id: 'a-mark', login: 'mark@example.com' };

function meter(id: string, over: Partial<StatusMeter> = {}): StatusMeter {
    return {
        id,
        channel_id: `${id}-1`,
        channel: 1,
        channels: 1,
        mac: 'AA:BB:CC:DD:EE:01',
        maker: 'Tapo',
        model: 'P110',
        kind: IN_SOCKET,
        name: null,
        ip: '10.0.0.9',
        enabled: true,
        account: LIZA,
        state: 'recording',
        gap_cause: null,
        since_ms: 0,
        last_reading: {
            ts_ms: NOW - 1_000,
            power_w: 2,
            voltage_v: 229.4,
            current_a: 5.38,
            relay_on: true,
        },
        strip: [],
        ...over,
    };
}

function machine(
    name: string,
    kind: string,
    status: MachineStatus,
    watts = 2,
    cycles = 0,
): StatusMachine {
    const id = `d-${name}`;
    const { last_reading } = meter(id);
    const fitted = ['offline', 'no_reading'].includes(status.code)
        ? meter(id, {
              state: 'gap',
              gap_cause: status.cause ?? null,
              since_ms: status.since_ms,
              last_reading: null,
          })
        : meter(id, {
              since_ms: status.since_ms,
              last_reading: { ...last_reading!, power_w: watts },
          });

    return {
        id: `m-${name}`,
        name,
        kind,
        meter: status.code === 'no_meter' ? null : fitted,
        cycle: null,
        cycles_today: cycles,
        load: null,
        status,
    };
}

const idle = machine('Washer 1', 'washer', { code: 'idle', since_ms: 0 });
const finished = machine('Washer 2', 'washer', {
    code: 'finished',
    since_ms: NOW - 5 * MIN,
});
const offline = machine('Dryer 1', 'dryer', {
    code: 'offline',
    since_ms: NOW - 9 * MIN,
    cause: 'meter_unreachable',
    next: { href: '/shops/4/meters#add' },
});
const bare = machine('Dryer 2', 'dryer', { code: 'no_meter', since_ms: 0 });
const running = machine(
    'Washer 3',
    'washer',
    { code: 'running', since_ms: NOW - 42 * MIN },
    1235,
    7,
);

function open(machines: StatusMachine[], unassigned: StatusMeter[] = []) {
    return render(
        <Status
            machines={machines}
            unassigned={unassigned}
            server_now_ms={NOW}
            threshold_ms={10_000}
        />,
    );
}

const noted = {
    status: 'in_progress',
    incomplete_reason: null,
    spans_gap: true,
    boundary_uncertain: true,
    profile_not_validated: true,
} as const;

/** The channel an event is of, by its old name and its new one. */
const onChannel = (meterId: string) => ({
    device_id: `${meterId}-1`,
    channel_id: `${meterId}-1`,
});

/** The stream says the machine has another status. */
function change(name: string, status: MachineStatus) {
    act(() => {
        FakeEventSource.last().open();
        FakeEventSource.last().send('state', {
            ...onChannel(`d-${name}`),
            machine_id: `m-${name}`,
            state: needsLook(status) ? 'gap' : 'recording',
            gap_cause: status.cause ?? null,
            since_ms: status.since_ms,
            status,
        });
    });
}

/** The rows of a part of the page. */
function rows(title: string): HTMLElement[] {
    const section = screen
        .getByRole('heading', { name: title })
        .closest('section')!;

    return [...section.querySelectorAll<HTMLElement>(':scope > ul > li')];
}

const names = (row: HTMLElement) =>
    [...row.querySelectorAll('[id^=meter-], [id^=machine-]')].map(
        (stopped) =>
            within(stopped as HTMLElement).getByRole('link').textContent,
    );

/** What can be pressed in a row besides the machines' names. */
const buttons = (row: HTMLElement) =>
    [...row.querySelectorAll('[data-slot=button]')].map((b) => [
        b.textContent,
        b.getAttribute('href'),
    ]);

const METERS = '/shops/4/meters';
const AGAIN = 'Reading starts again by itself.';

/** What each cause says to do, and where its button leads. */
const FIXES: {
    status: Pick<MachineStatus, 'code' | 'cause' | 'next'>;
    advice: string;
    button?: [string, string];
}[] = [
    ...['meter_unreachable', 'meter_restarted'].map((cause) => ({
        status: {
            code: 'offline',
            cause,
            next: { href: `${METERS}#add` },
        },
        advice: 'Check that it has power, then look for it on the network.',
        button: ['Find meter', `${METERS}#add`] as [string, string],
    })),
    {
        status: {
            code: 'offline',
            cause: 'auth_failed',
            next: { href: `${METERS}#password-d1` },
        },
        advice: 'The password of liza@example.com was refused.',
        button: ['New password', `${METERS}#password-d1`],
    },
    {
        status: { code: 'no_reading', cause: 'router_unreachable' },
        advice: `Check that the router is on. ${AGAIN}`,
    },
    {
        status: { code: 'no_reading', cause: 'server_offline' },
        advice: `Check the server's cable or Wi-Fi. ${AGAIN}`,
    },
    { status: { code: 'offline', cause: 'server_stopped' }, advice: AGAIN },
    { status: { code: 'offline' }, advice: AGAIN },
    {
        status: { code: 'no_meter' },
        advice: 'It is recorded once it has a meter.',
        button: ['Add a meter', `${METERS}#add`],
    },
];

function cards(): string[] {
    return screen
        .getAllByRole('article')
        .map((a) => a.getAttribute('aria-label') ?? '');
}

describe('Status', () => {
    it('f011 AS3-1 lists running machines first, then ready ones, then those that need a look', () => {
        open([offline, idle, bare, finished, running]);

        expect(
            screen
                .getAllByRole('heading', { level: 2 })
                .map((h) => h.textContent),
        ).toEqual(['Running', 'Ready', 'Needs a look']);
        expect(cards()).toEqual(['Washer 3', 'Washer 1', 'Washer 2']);
        expect(rows('Needs a look').map(names)).toEqual([
            ['Dryer 1'],
            ['Dryer 2'],
        ]);
        expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(
            '1 running',
        );
        expect(screen.getByText(/2 ready/).textContent).toBe(
            '2 ready · 2 need a look',
        );
    });

    it('f011 AS3-1 shows a running machine large, with watts, last minute, how long and cycles', () => {
        open([idle, running]);
        const card = screen.getByRole('article', { name: 'Washer 3' });

        expect(card.dataset.size).toBe('large');
        expect(card.textContent).toContain('1,235 W');
        expect(card.textContent).toContain('42 min');
        expect(card.textContent).toContain('7 cycles today');
        expect(card.querySelectorAll('[data-strip] > span')).toHaveLength(60);
        expect(
            screen.getByRole('article', { name: 'Washer 1' }).dataset.size,
        ).toBe('small');
    });

    it('f019 AS4-1 says once why machines are stopped and what to do, for every cause', () => {
        for (const { status, advice, button } of FIXES) {
            const washer = (n: number) =>
                machine(`Washer ${n}`, 'washer', {
                    ...status,
                    since_ms: NOW - n * MIN,
                });
            open([1, 2].map(washer));
            const [row, ...others] = rows('Needs a look');
            const said = row.textContent;
            const why = status.cause && CAUSES[status.cause as 'meter_error'];

            expect(others).toEqual([]);
            expect(names(row)).toEqual(['Washer 1', 'Washer 2']);
            expect(row.querySelectorAll('[data-picture=washer]')).toHaveLength(
                2,
            );
            expect(buttons(row)).toEqual(button ? [button] : []);
            expect(said.split(advice)).toHaveLength(2);
            expect(said.split(AGAIN).length).toBe(
                advice.includes(AGAIN) ? 2 : 1,
            );

            if (why) {
                expect(said.split(why)).toHaveLength(2);
            } else {
                expect(row.querySelector('[data-cause]')).toBeNull();
            }

            cleanup();
        }
    });

    it('f019 AS4-1 gives each machine in a row its status, since when and its cycles', () => {
        const cut = { ...offline.status, cycle: noted };
        open([
            { ...offline, status: cut, cycles_today: 3 },
            machine('Dryer 5', 'dryer', offline.status, 2, 2),
            machine('Dryer 6', 'dryer', offline.status),
        ]);
        const [row] = rows('Needs a look');
        const [first, second, third] = [
            ...row.querySelectorAll('[id^=meter-]'),
        ].map((stopped) => stopped.textContent);

        expect(first).toContain('Offline');
        expect(first).toContain('since 5:51 AM');
        expect(first).toContain('A cycle was running');
        expect(first).not.toContain('today');
        expect(second).toContain('2 cycles today');
        expect(third).not.toContain('today');
        expect(
            within(row)
                .getByRole('link', { name: 'Dryer 1' })
                .getAttribute('href'),
        ).toBe(machineReadings.index.url('4', 'm-Dryer 1'));
        expect(
            screen.getByText(
                'Nothing is recorded for these until they are fixed.',
            ),
        ).toBeTruthy();
    });

    it('f019 SC-008 makes one row for each thing that is wrong, however many it stopped', () => {
        for (const many of [1, 5]) {
            const all = FIXES.flatMap(({ status }, i) =>
                Array.from({ length: many }, (_, n) =>
                    machine(`Dryer ${i}${n}`, 'dryer', {
                        ...status,
                        since_ms: 0,
                    }),
                ),
            );
            open(all);
            const found = rows('Needs a look');

            expect(found).toHaveLength(FIXES.length);
            found.forEach((row) => {
                expect(names(row)).toHaveLength(many);
                expect(buttons(row).length).toBeLessThanOrEqual(1);
            });
            // The refused password, the other Offline ones, No reading, then No meter.
            expect(found.map((row) => names(row)[0])).toEqual(
                [2, 0, 1, 5, 6, 3, 4, 7].map((i) => `Dryer ${i}0`),
            );
            cleanup();
        }
    });

    it('f019 AS4-3 names the account of a refused password, each account in its own row', () => {
        const refused = (name: string, account: typeof LIZA) => {
            const m = machine(name, 'washer', {
                code: 'offline',
                since_ms: 0,
                cause: 'auth_failed',
                next: { href: `${METERS}#password-d-${name}` },
            });

            return { ...m, meter: { ...m.meter!, account } };
        };
        open([
            refused('Washer 1', MARK),
            refused('Washer 2', LIZA),
            refused('Washer 3', MARK),
        ]);
        const [mark, liza, ...others] = rows('Needs a look');

        expect(others).toEqual([]);
        expect(names(mark)).toEqual(['Washer 1', 'Washer 3']);
        expect(mark.textContent).toContain(
            'The password of mark@example.com was refused.',
        );
        expect(buttons(mark)).toEqual([
            ['New password', `${METERS}#password-d-Washer 1`],
        ]);
        expect(names(liza)).toEqual(['Washer 2']);
        expect(liza.textContent).toContain('liza@example.com');
        expect(buttons(liza)).toEqual([
            ['New password', `${METERS}#password-d-Washer 2`],
        ]);
    });

    it('f019 AS4-5 leads to Add meter when no meter is free', () => {
        open([bare]);
        expect(buttons(rows('Needs a look')[0])).toEqual([
            ['Add a meter', `${METERS}#add`],
        ]);
        cleanup();

        // With one, it opens the form over Status, so it leads nowhere.
        open([bare], [meter('d-spare')]);
        expect(buttons(rows('Needs a look')[0])).toEqual([
            ['Add a meter', null],
        ]);
    });

    it('f019 AS4-6 lists each meter without a machine with its power as it changes', () => {
        open([idle], [meter('d-spare', { mac: 'AA:BB:CC:DD:EE:07' })]);
        const [row] = rows('Meters without a machine');

        expect(row.id).toBe('meter-d-spare');
        expect(row.textContent).toContain('P110');
        expect(row.textContent).toContain('Online');
        expect(row.textContent).toContain('2 W · 229.4 V · 5.38 A');
        expect(row.textContent).toContain('10.0.0.9');
        expect(row.textContent).toContain('AA:BB:CC:DD:EE:07');
        expect(buttons(row)).toEqual([['Choose machine', null]]);
        expect(
            screen.getByText(
                'No cycles are counted for a meter until it is on a machine.',
            ),
        ).toBeTruthy();

        act(() => {
            FakeEventSource.last().open();
            FakeEventSource.last().send('reading', {
                ...onChannel('d-spare'),
                ts_ms: NOW,
                power_w: 1186,
                voltage_v: 228.1,
                current_a: 5.2,
            });
        });
        expect(row.textContent).toContain('1,186 W · 228.1 V · 5.20 A');
    });

    it('f019 AS4-6 says why a meter without a machine is not read, and since when', () => {
        const gap = { state: 'gap', since_ms: NOW - 9 * MIN };
        const silent = [
            meter('d-1', { ...gap, gap_cause: 'meter_unreachable' }),
            meter('d-2', { ...gap, gap_cause: 'router_unreachable' }),
            meter('d-3', {
                enabled: false,
                state: 'disabled',
                since_ms: NOW - 9 * MIN,
            }),
        ];
        open([idle], silent);
        const said = rows('Meters without a machine').map((row) => [
            row.querySelector('[data-state]')?.textContent,
            row.querySelector('[data-power]')?.textContent,
        ]);

        expect(said).toEqual([
            ['Offline', `${CAUSES.meter_unreachable} since 5:51 AM`],
            ['No reading', `${CAUSES.router_unreachable} since 5:51 AM`],
            ['Disabled', 'Disabled since 5:51 AM'],
        ]);
    });

    it('f019 AS4-6 leads to Machines from a meter without one in a shop without a machine', () => {
        open([], [meter('d-spare')]);

        expect(buttons(rows('Meters without a machine')[0])).toEqual([
            ['Add a machine', '/shops/4/machines'],
        ]);
    });

    it('f019 AS4-11 leads from the count in the header to the machines that need a look', () => {
        const count = () =>
            within(screen.getByRole('banner')).getByRole('link');

        open([idle, offline, bare]);
        expect(count().textContent).toBe('2 need a look');
        expect(
            document.querySelector(count().getAttribute('href')!)?.textContent,
        ).toBe('Needs a look');
        cleanup();

        open([bare]);
        expect(count().textContent).toBe('1 needs a look');
    });

    it('f011 AS3-1 says so when nothing runs, and starts with the ready machines', () => {
        open([offline, idle]);

        expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(
            'Nothing is running',
        );
        expect(
            screen.getAllByRole('heading', { level: 2 })[0].textContent,
        ).toBe('Ready');
    });

    it('f011 AS3-5 moves a machine to Running when the stream says so, and says it once', () => {
        const { container } = open([idle, offline]);

        act(() => {
            FakeEventSource.last().open();
            FakeEventSource.last().send('state', {
                ...onChannel('d-Washer 1'),
                machine_id: 'm-Washer 1',
                state: 'recording',
                gap_cause: null,
                since_ms: NOW,
                status: { code: 'running', since_ms: NOW },
            });
        });

        const card = screen.getByRole('article', { name: 'Washer 1' });
        expect(card.dataset.size).toBe('large');
        expect(card.querySelector('[data-moves]')).toBeTruthy();
        // The card is a new element in another group, so its own live region is silent.
        expect(container.querySelector('[data-moved]')?.textContent).toBe(
            'Washer 1: Running',
        );
    });

    it('f019 AS4-10 says it when a machine goes from one problem to another', () => {
        const { container } = open([idle, offline]);
        const status = {
            code: 'no_reading',
            cause: 'router_unreachable',
            since_ms: NOW,
        };
        change('Dryer 1', status);

        const said = container.querySelector('[data-moved]')?.textContent;
        expect(said).toBe('Dryer 1: No reading');
    });

    it('f019 AS4-10 keeps the button of a row while machines leave and join it', () => {
        const other = machine('Washer 1', 'washer', offline.status);
        open([other, offline]);
        const scan = () => screen.getByRole('link', { name: 'Find meter' });
        const button = scan();
        button.focus();

        change('Washer 1', { code: 'idle', since_ms: NOW });
        expect(names(rows('Needs a look')[0])).toEqual(['Dryer 1']);
        expect(scan()).toBe(button);

        change('Washer 1', offline.status);
        expect(names(rows('Needs a look')[0])).toHaveLength(2);
        expect(scan()).toBe(button);
        expect(document.activeElement).toBe(button);
    });

    it('f019 AS4-10 reads the meters again with the machines they may be on', () => {
        render(
            <LiveShopProvider shopId="4">
                <Status
                    machines={[bare]}
                    unassigned={[meter('d-spare')]}
                    server_now_ms={NOW}
                    threshold_ms={10_000}
                />
            </LiveShopProvider>,
        );
        act(() => {
            FakeEventSource.last().open();
            FakeEventSource.last().send('queue', { revision: 2 });
        });

        expect(reload.mock.lastCall?.[0].only).toEqual([
            'machines',
            'unassigned',
        ]);
    });

    it('f014 AS5-5 shows the order in a machine by number and name', () => {
        const orders = [{ id: 'o27', number: 27, name: 'Ana' }];
        open([{ ...running, load: { orders, again: false } }, idle]);
        const card = screen.getByRole('article', { name: 'Washer 3' });

        expect(
            within(card).getByRole('link', { name: '27 Ana' }),
        ).toHaveProperty('pathname', '/orders/o27');
        expect(card.textContent).toContain('Order 27 Ana');
        expect(
            screen.getByRole('article', { name: 'Washer 1' }).textContent,
        ).not.toContain('Order');
    });

    it('f014 AS5-5 says which order was the last in a machine that started again', () => {
        const orders = [
            { id: 'o27', number: 27, name: 'Ana' },
            { id: 'o28', number: 28, name: null },
        ];
        open([
            { ...running, load: { orders: orders.slice(0, 1), again: true } },
            { ...idle, load: { orders, again: true } },
        ]);

        expect(
            screen.getByRole('article', { name: 'Washer 3' }).textContent,
        ).toContain('It started again. The last order in it was 27.');
        expect(
            screen.getByRole('article', { name: 'Washer 1' }).textContent,
        ).toContain('The last orders in it were 27 and 28.');
    });

    it('f019 AS4-8 speaks of every note on a cycle but the general profile', () => {
        open([
            { ...running, status: { ...running.status, cycle: noted } },
            {
                ...finished,
                status: {
                    ...finished.status,
                    cycle: {
                        ...noted,
                        status: 'incomplete',
                        incomplete_reason: 'stopped_midway',
                    },
                },
            },
        ]);
        const notes = (name: string) =>
            [
                ...screen
                    .getByRole('article', { name })
                    .querySelectorAll('[data-note]'),
            ].map((note) => note.textContent);

        expect(notes('Washer 3')).toEqual([
            CYCLES.spans_gap,
            CYCLES.boundary_uncertain,
        ]);
        expect(notes('Washer 2')).toEqual([
            `${CYCLES.incomplete}: ${CYCLES.stopped_midway}`,
            CYCLES.spans_gap,
            CYCLES.boundary_uncertain,
        ]);
        expect(document.body.textContent).not.toMatch(/profile|not checked/i);
    });

    it('f019 AS4-8 leaves the general profile to the cycle history and Machines', () => {
        const cycle: Cycle = {
            ...noted,
            id: 'c1',
            started_ms: NOW,
            ended_ms: null,
            energy_wh: null,
            peak_w: null,
            gaps: [],
            profile: { key: 'general', version: 1, name: 'General washer' },
        };
        const day = {
            date: '2026-12-24',
            count: 1,
            items: [{ type: 'cycle' as const, cycle }],
        };
        render(
            <CycleHistory
                tz="UTC"
                olderHref={null}
                history={{ before: null, days: [day] }}
            />,
        );
        const general = {
            id: 'p1',
            key: 'general',
            version: 1,
            name: 'General washer',
            validated: false,
        } as ProfileOption;

        expect(screen.getByText(CYCLES.profile_not_validated)).toBeTruthy();
        expect(profileLabel(general, [general])).toBe(
            'General washer, not validated',
        );
    });

    it('offers to add meters to a shop with no machine', () => {
        open([]);

        expect(
            screen
                .getByRole('link', { name: 'Add a meter' })
                .getAttribute('href'),
        ).toBe('/shops/4/meters#add');
    });
});
