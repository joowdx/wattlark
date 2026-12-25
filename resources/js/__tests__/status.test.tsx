import { act, cleanup, render, screen, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FakeEventSource } from '@/__tests__/fakeEventSource';
import CycleHistory from '@/components/CycleHistory';
import { profileLabel } from '@/lib/profiles';
import Status from '@/pages/Status';
import type { StatusMachine } from '@/pages/Status';
import type { Cycle, MachineStatus, ProfileOption } from '@/types';

// 011 AS3-1: Status starts with the machines that are running, then the ones that are ready, then
// the ones that need a look with what is wrong and what to do.

const { CYCLES } = vi.hoisted(() => ({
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
                causes: { plug_unreachable: 'Plug not answering' },
                cycles: CYCLES,
                kinds: {},
                states: {},
                statuses: {
                    running: 'Running',
                    finished: 'Finished',
                    idle: 'Idle',
                    offline: 'Offline',
                    no_plug: 'No plug',
                    connecting: 'Connecting',
                },
            },
        },
    }),
    Head: () => null,
    Link: ({ href, children }: { href: string; children: ReactNode }) => (
        <a href={href}>{children}</a>
    ),
    router: { reload: vi.fn() },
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

function machine(
    name: string,
    kind: string,
    status: MachineStatus,
    watts = 2,
    cycles = 0,
): StatusMachine {
    const recording = !['offline', 'no_plug'].includes(status.code);

    return {
        id: `m-${name}`,
        name,
        kind,
        device:
            status.code === 'no_plug'
                ? null
                : {
                      id: `d-${name}`,
                      mac: 'AA:BB:CC:DD:EE:01',
                      model: 'P110',
                      ip: '10.0.0.9',
                      enabled: true,
                      state: recording ? 'recording' : 'gap',
                      gap_cause: recording ? null : 'plug_unreachable',
                      since_ms: status.since_ms,
                      last_reading: recording
                          ? {
                                ts_ms: NOW - 1_000,
                                power_w: watts,
                                voltage_v: 229.4,
                                current_a: 5.38,
                                relay_on: true,
                            }
                          : null,
                      strip: [],
                  },
        cycle: null,
        cycles_today: cycles,
        load: null,
        status,
    } as StatusMachine;
}

const idle = machine('Washer 1', 'washer', { code: 'idle', since_ms: 0 });
const finished = machine('Washer 2', 'washer', {
    code: 'finished',
    since_ms: NOW - 5 * MIN,
});
const offline = machine('Dryer 1', 'dryer', {
    code: 'offline',
    since_ms: NOW - 9 * MIN,
    cause: 'plug_unreachable',
    next: { text: 'Scan the network', href: '/shops/4/plugs#scan' },
});
const bare = machine('Dryer 2', 'dryer', { code: 'no_plug', since_ms: 0 });
const running = machine(
    'Washer 3',
    'washer',
    { code: 'running', since_ms: NOW - 42 * MIN },
    1235,
    7,
);

function open(machines: StatusMachine[]) {
    return render(
        <Status
            machines={machines}
            unassigned={[]}
            server_now_ms={NOW}
            threshold_ms={10_000}
        />,
    );
}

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
        expect(cards()).toEqual([
            'Washer 3',
            'Washer 1',
            'Washer 2',
            'Dryer 1',
            'Dryer 2',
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

    it('f011 AS3-1 says why a machine needs a look and what to do', () => {
        open([offline, bare]);
        const section = screen
            .getByRole('heading', { name: 'Needs a look' })
            .closest('section')!;
        const [first, second] = within(section).getAllByRole('article');

        expect(first.textContent).toContain('Plug not answering');
        expect(
            within(first)
                .getByRole('link', { name: 'Scan the network' })
                .getAttribute('href'),
        ).toBe('/shops/4/plugs#scan');
        expect(
            within(second)
                .getByRole('link', { name: 'Fit a plug' })
                .getAttribute('href'),
        ).toBe('/shops/4/machines');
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
                device_id: 'd-Washer 1',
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

    const noted = {
        status: 'in_progress',
        incomplete_reason: null,
        spans_gap: true,
        boundary_uncertain: true,
        profile_not_validated: true,
    } as const;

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

    it('offers to add plugs to a shop with no machine', () => {
        open([]);

        expect(
            screen
                .getByRole('link', { name: 'Add plugs' })
                .getAttribute('href'),
        ).toBe('/shops/4/plugs');
    });
});
