import { cleanup, render, screen, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import CycleBadge from '@/components/CycleBadge';
import CycleHistory from '@/components/CycleHistory';
import MachineCard from '@/components/MachineCard';
import { bandBoxes } from '@/components/PowerChart';
import { applyCycle } from '@/hooks/useLiveShop';
import type { LiveCycle } from '@/hooks/useLiveShop';
import type { Cycle } from '@/types';

// spec 002 US4: cycles on the owner screens. Every status, reason and flag reads as words, never
// colour alone (FR-016); the card and history follow the live `cycle` events.

// The words of src/http/resources/labels.rs CYCLE_WORDS.
const CYCLES: Record<string, string> = {
    in_progress: 'In progress',
    complete: 'Complete',
    incomplete: 'Incomplete',
    start_in_gap: 'Start not recorded (metering gap)',
    end_in_gap: 'End not recorded (metering gap)',
    stopped_midway: 'Stopped before the final spin',
    meter_changed: 'Meter moved during the cycle',
    spans_gap: 'Metering gap during the cycle',
    boundary_uncertain: 'Boundary with the next cycle unclear',
    profile_not_validated: 'General profile, not checked on this machine',
};

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        props: {
            labels: {
                causes: { meter_restarted: 'The meter restarted' },
                kinds: {},
                states: { recording: 'Online' },
                statuses: {
                    running: 'Running',
                    finished: 'Finished',
                    idle: 'Idle',
                    offline: 'Offline',
                },
                cycles: CYCLES,
            },
        },
    }),
    Link: ({ href, children }: { href: string; children: ReactNode }) => (
        <a href={href}>{children}</a>
    ),
}));

afterEach(cleanup);

const TZ = 'Asia/Manila';
const T0 = Date.UTC(2026, 11, 5, 1, 0, 0); // 09:00 in Manila

function cycle(over: Partial<Cycle> = {}): Cycle {
    return {
        id: 'c1',
        started_ms: T0,
        ended_ms: null,
        status: 'in_progress',
        incomplete_reason: null,
        spans_gap: false,
        boundary_uncertain: false,
        profile_not_validated: false,
        energy_wh: null,
        peak_w: null,
        gaps: [],
        profile: {
            key: 'lg-front-loader',
            version: 1,
            name: 'LG front loader',
        },
        ...over,
    };
}

describe('CycleBadge', () => {
    it.each(['in_progress', 'complete', 'incomplete'] as const)(
        'says the %s status in words',
        (status) => {
            render(<CycleBadge cycle={cycle({ status })} />);
            expect(screen.getByText(CYCLES[status])).toBeTruthy();
        },
    );

    it.each([
        'start_in_gap',
        'end_in_gap',
        'stopped_midway',
        'meter_changed',
    ] as const)('says why it is incomplete: %s', (reason) => {
        render(
            <CycleBadge
                cycle={cycle({
                    status: 'incomplete',
                    incomplete_reason: reason,
                })}
            />,
        );
        expect(screen.getByText(CYCLES[reason])).toBeTruthy();
    });

    it('says every flag in words', () => {
        const { container } = render(
            <CycleBadge
                cycle={cycle({
                    status: 'complete',
                    spans_gap: true,
                    boundary_uncertain: true,
                    profile_not_validated: true,
                })}
            />,
        );

        for (const flag of [
            'spans_gap',
            'boundary_uncertain',
            'profile_not_validated',
        ]) {
            expect(
                container.querySelector(`[data-flag="${flag}"]`)?.textContent,
            ).toBe(CYCLES[flag]);
        }
    });
});

describe('applyCycle', () => {
    const event = (c: Cycle, today: number): LiveCycle => ({
        cycle: c,
        cycles_today: today,
        channel_id: 'd1',
        meter_id: 'm1',
        machine_id: 'm1',
    });

    it('shows an opened cycle and clears it when it closes', () => {
        const opened = applyCycle(undefined, event(cycle(), 1));
        expect(opened.cycle?.id).toBe('c1');
        expect(opened.cycles_today).toBe(1);

        const closed = applyCycle(
            opened,
            event(cycle({ status: 'complete', ended_ms: T0 + 1 }), 1),
        );
        expect(closed.cycle).toBeNull();
    });

    it('keeps the open cycle when a late event closes an older one', () => {
        const open = applyCycle(undefined, event(cycle({ id: 'c2' }), 2));
        const late = applyCycle(
            open,
            event(cycle({ id: 'c1', status: 'complete', ended_ms: T0 }), 2),
        );
        expect(late.cycle?.id).toBe('c2');
    });
});

describe('MachineCard cycles', () => {
    const notes = {
        status: 'in_progress',
        incomplete_reason: null,
        spans_gap: true,
        boundary_uncertain: false,
        profile_not_validated: false,
    } as const;

    it("shows a running cycle's notes and the count today", () => {
        render(
            <MachineCard
                name="Washer 1"
                kind="washer"
                href="/readings"
                status={{ code: 'running', since_ms: T0, cycle: notes }}
                watts={500}
                nowMs={T0 + 60_000}
                tz={TZ}
                strip={[]}
                cyclesToday={3}
            />,
        );
        const card = screen.getByRole('article', { name: 'Washer 1' });

        expect(card.textContent).toContain('3 cycles today');
        expect(card.textContent).toContain(CYCLES.spans_gap);
    });

    it('says the count today without a cycle', () => {
        render(
            <MachineCard
                name="Dryer 1"
                kind="dryer"
                href="/readings"
                status={{ code: 'idle', since_ms: T0 }}
                watts={3}
                nowMs={T0}
                tz={TZ}
                strip={[]}
                cyclesToday={1}
            />,
        );
        const card = screen.getByRole('article', { name: 'Dryer 1' });

        expect(card.textContent).toContain('1 cycle today');
    });

    it("says how long ago a cycle finished, with an incomplete cycle's words", () => {
        render(
            <MachineCard
                name="Washer 1"
                kind="washer"
                href="/readings"
                status={{
                    code: 'finished',
                    since_ms: T0 - 4 * 60_000,
                    cycle: {
                        ...notes,
                        status: 'incomplete',
                        incomplete_reason: 'stopped_midway',
                        spans_gap: false,
                    },
                }}
                watts={2}
                nowMs={T0}
                tz={TZ}
                strip={[]}
                cyclesToday={2}
            />,
        );
        const card = screen.getByRole('article', { name: 'Washer 1' });

        expect(card.querySelector('[data-status]')?.textContent).toBe(
            'Finished',
        );
        expect(card.textContent).toContain('4 min 0 s ago');
        expect(card.textContent).toContain(CYCLES.incomplete);
        expect(card.textContent).toContain(CYCLES.stopped_midway);
    });

    it('adds no cycle words to a complete finish', () => {
        render(
            <MachineCard
                name="Washer 2"
                kind="washer"
                href="/readings"
                status={{
                    code: 'finished',
                    since_ms: T0 - 60_000,
                    cycle: { ...notes, status: 'complete', spans_gap: false },
                }}
                watts={2}
                nowMs={T0}
                tz={TZ}
                strip={[]}
                cyclesToday={0}
            />,
        );
        const card = screen.getByRole('article', { name: 'Washer 2' });

        expect(card.textContent).not.toContain(CYCLES.complete);
    });

    function badges(name: string) {
        return screen
            .getByRole('article', { name })
            .querySelectorAll('[data-status]');
    }

    it('f009 SC-001 gives each card one status badge', () => {
        render(
            <>
                <MachineCard
                    name="Washer 1"
                    kind="washer"
                    href="/readings"
                    status={{ code: 'running', since_ms: T0, cycle: notes }}
                    state="recording"
                    watts={10}
                    nowMs={T0}
                    tz={TZ}
                    strip={[]}
                    cyclesToday={1}
                />
                <MachineCard
                    name="Washer 2"
                    kind="washer"
                    href="/readings"
                    status={{ code: 'idle', since_ms: T0 }}
                    state="recording"
                    watts={2}
                    nowMs={T0}
                    tz={TZ}
                    strip={[]}
                    cyclesToday={0}
                />
                <MachineCard
                    name="Washer 3"
                    kind="washer"
                    href="/readings"
                    status={{ code: 'finished', since_ms: T0, cycle: notes }}
                    state="recording"
                    watts={2}
                    nowMs={T0}
                    tz={TZ}
                    strip={[]}
                    cyclesToday={1}
                />
            </>,
        );

        for (const [name, word] of [
            ['Washer 1', 'Running'],
            ['Washer 2', 'Idle'],
            ['Washer 3', 'Finished'],
        ]) {
            expect(badges(name)).toHaveLength(1);
            expect(badges(name)[0].textContent).toBe(word);
        }
    });
});

describe('bandBoxes', () => {
    it('clips bands to the window and runs an open one to its end', () => {
        const boxes = bandBoxes(
            [
                { from_ms: -50, to_ms: 50, label: 'a' },
                { from_ms: 80, to_ms: null, label: 'b' },
                { from_ms: 200, to_ms: 300, label: 'outside' },
            ],
            0,
            100,
            1000,
        );

        expect(boxes).toEqual([
            { x: 0, w: 500, label: 'a' },
            { x: 800, w: 200, label: 'b' },
        ]);
    });
});

describe('CycleHistory', () => {
    it('lists days newest first with counts, uncounted gaps and the older link', () => {
        render(
            <CycleHistory
                tz={TZ}
                olderHref="/older"
                history={{
                    before: '2026-11-28',
                    days: [
                        {
                            date: '2026-12-05',
                            count: 1,
                            items: [
                                {
                                    type: 'gap',
                                    event_id: 'e1',
                                    cause: 'meter_restarted',
                                    started_ms: T0 + 7_200_000,
                                    ended_ms: T0 + 7_300_000,
                                },
                                {
                                    type: 'cycle',
                                    cycle: cycle({
                                        status: 'complete',
                                        ended_ms: T0 + 3_000_000,
                                        energy_wh: 412,
                                        peak_w: 1900,
                                    }),
                                },
                            ],
                        },
                        {
                            date: '2026-12-04',
                            count: 0,
                            items: [
                                {
                                    type: 'unrecognised',
                                    started_ms: T0 - 86_400_000,
                                    ended_ms: T0 - 86_000_000,
                                    energy_wh: 3.5,
                                    peak_w: 120,
                                },
                            ],
                        },
                    ],
                }}
            />,
        );

        const today = screen.getByRole('region', {
            name: 'Sat, 5 Dec 2026, 1 cycle',
        });
        expect(within(today).getByText('Not counted')).toBeTruthy();
        expect(within(today).getByText('The meter restarted')).toBeTruthy();
        expect(within(today).getByText('Complete')).toBeTruthy();
        expect(today.textContent).toContain('412 Wh · peak 1,900 W');

        const yesterday = screen.getByRole('region', {
            name: 'Fri, 4 Dec 2026, 0 cycles',
        });
        expect(
            within(yesterday).getByText('Activity that was not a cycle'),
        ).toBeTruthy();

        expect(
            screen
                .getByRole('link', { name: 'Older days' })
                .getAttribute('href'),
        ).toBe('/older');
    });
});
