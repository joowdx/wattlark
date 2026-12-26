import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import ConfirmButton from '@/components/ConfirmButton';
import FormError from '@/components/FormError';
import MachineCard, { STRIP_SECONDS } from '@/components/MachineCard';
import MachineStatusBadge, {
    OfflineDetail,
} from '@/components/MachineStatusBadge';
import { ShopTime } from '@/components/ShopTime';

// The shared pieces of the owner screens (T077): the machine card and its gap border, the
// confirm step, the form's refusal line and shop time.

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        props: {
            labels: {
                causes: {
                    meter_unreachable: 'Meter not answering on the network',
                },
                kinds: {},
                states: { gap: 'Offline', recording: 'Online' },
                statuses: {
                    running: 'Running',
                    finished: 'Finished',
                    idle: 'Idle',
                    offline: 'Offline',
                    no_reading: 'No reading',
                    connecting: 'Connecting',
                    switched_off: 'Switched off',
                    disabled: 'Disabled',
                    no_meter: 'No meter',
                },
            },
        },
    }),
    Head: () => null,
    Link: ({ href, children }: { href: string; children: ReactNode }) => (
        <a href={href}>{children}</a>
    ),
}));

afterEach(cleanup);

const NOW = Date.UTC(2026, 11, 4, 14, 7, 32);
const TZ = 'Europe/London';

function strip(missed: number[]): (number | null)[] {
    return Array.from({ length: STRIP_SECONDS }, (_, i) =>
        missed.includes(i) ? null : 1200,
    );
}

describe('MachineCard', () => {
    const MIN = 60_000;

    it('shows a machine with its one status and its 60-second strip', () => {
        render(
            <MachineCard
                name="Washer 1"
                kind="washer"
                href="/readings"
                status={{ code: 'idle', since_ms: NOW - 30 * MIN }}
                state="recording"
                watts={1234}
                volts={230.4}
                amps={5.4}
                ageMs={1500}
                nowMs={NOW}
                tz={TZ}
                strip={strip([10, 11])}
                cyclesToday={0}
            />,
        );
        const card = screen.getByRole('article', { name: 'Washer 1' });

        expect(card.className).not.toContain('border-destructive');
        expect(card.querySelectorAll('[data-status]')).toHaveLength(1);
        expect(card.querySelector('[data-status]')?.textContent).toBe('Idle');
        expect(card.textContent).not.toContain('Online');
        expect(card.textContent).toContain('1.5 s ago');
        expect(card.querySelectorAll('[data-strip] > span')).toHaveLength(60);
        expect(card.querySelectorAll('[data-missed]')).toHaveLength(2);
    });

    it('scales the strip to its own peak, so a 300 W motor fills it and standby stays low', () => {
        const values = Array.from({ length: STRIP_SECONDS }, (_, i) =>
            i < 30 ? 3 : 300,
        );
        render(
            <MachineCard
                name="Dryer 1"
                kind="dryer"
                href="/readings"
                status={{ code: 'running', since_ms: NOW - MIN }}
                watts={300}
                nowMs={NOW}
                tz={TZ}
                strip={values}
                cyclesToday={0}
            />,
        );
        const bars = screen
            .getByRole('article', { name: 'Dryer 1' })
            .querySelectorAll<HTMLElement>('[data-strip] > span');

        expect(bars[59].style.height).toBe('max(1px, 60%)');
        expect(bars[0].style.height).toBe('max(1px, 0.6%)');
    });
});

describe('OfflineDetail', () => {
    const offline = {
        code: 'offline',
        since_ms: NOW - 125_000,
        cause: 'meter_unreachable',
        next: { href: '/shops/s1/meters#add' },
    };

    it('says on the page of a machine why it is not read and what to do', () => {
        const { container } = render(
            <OfflineDetail status={offline} machine="Dryer 1" meter={null} />,
        );

        expect(container.textContent).toContain(
            'Meter not answering on the network',
        );
        expect(container.textContent).toContain(
            'Check that it has power, then look for it on the network.',
        );
        expect(
            screen
                .getByRole('link', { name: 'Find meter' })
                .getAttribute('href'),
        ).toBe('/shops/s1/meters#add');
        expect(container.textContent).not.toContain('A cycle was running');
    });

    it('says that a cycle was running, and offers nothing where nothing can be done', () => {
        const cycle = {
            status: 'in_progress',
            incomplete_reason: null,
            spans_gap: false,
            boundary_uncertain: false,
            profile_not_validated: false,
        } as const;
        const { container } = render(
            <OfflineDetail
                status={{ code: 'no_reading', since_ms: NOW, cycle }}
                machine="Dryer 1"
                meter={null}
            />,
        );

        expect(container.textContent).toBe(
            'A cycle was runningReading starts again by itself.',
        );
        expect(screen.queryByRole('link')).toBeNull();
    });
});

describe('MachineStatusBadge', () => {
    const MIN = 60_000;
    const words = {
        running: 'Running',
        finished: 'Finished',
        idle: 'Idle',
        offline: 'Offline',
        no_reading: 'No reading',
        connecting: 'Connecting',
        switched_off: 'Switched off',
        disabled: 'Disabled',
        no_meter: 'No meter',
    } as const;

    it('shows one badge with the word for each status', () => {
        for (const [code, word] of Object.entries(words)) {
            const { container } = render(
                <MachineStatusBadge
                    status={{ code, since_ms: NOW - MIN }}
                    nowMs={NOW}
                    tz={TZ}
                />,
            );
            const badges = container.querySelectorAll('[data-status]');

            expect(badges).toHaveLength(1);
            expect(badges[0].getAttribute('data-status')).toBe(code);
            expect(badges[0].textContent).toBe(word);
            cleanup();
        }
    });

    it('ticks the duration outside the live region', () => {
        const { container } = render(
            <MachineStatusBadge
                status={{ code: 'running', since_ms: NOW - 32 * MIN }}
                nowMs={NOW}
                tz={TZ}
            />,
        );
        const live = container.querySelector('[aria-live]');

        expect(live?.textContent).toBe('Running');
        expect(container.textContent).toContain('32 min');
    });

    it('adds the day to a since that is not today', () => {
        const { container } = render(
            <MachineStatusBadge
                status={{ code: 'offline', since_ms: NOW - 24 * 60 * MIN }}
                nowMs={NOW}
                tz={TZ}
            />,
        );

        expect(container.textContent).toContain('since Dec 3, 2:07 PM');
    });

    it('says how long ago a cycle finished', () => {
        const { container } = render(
            <MachineStatusBadge
                status={{ code: 'finished', since_ms: NOW - 4 * MIN }}
                nowMs={NOW}
                tz={TZ}
            />,
        );

        expect(container.textContent).toContain('4 min 0 s ago');
    });
});

describe('FormError', () => {
    it('shows nothing for a field refusal', () => {
        const { container } = render(
            <FormError errors={{ _code: 'invalid', name: 'x' }} />,
        );

        expect(container.innerHTML).toBe('');
    });

    it('shows the sentence of a whole-form refusal as an alert', () => {
        render(
            <FormError
                errors={{
                    _code: 'meter_assigned_elsewhere',
                    _form: 'This meter is assigned to another machine.',
                }}
            />,
        );
        const alert = screen.getByRole('alert');

        expect(alert.dataset.code).toBe('meter_assigned_elsewhere');
        expect(alert.textContent).toBe(
            'This meter is assigned to another machine.',
        );
    });
});

describe('ConfirmButton', () => {
    it('asks first, then confirms', () => {
        const onConfirm = vi.fn();
        render(
            <ConfirmButton
                title="Disable this meter?"
                description="Recording stops."
                confirmLabel="Disable"
                onConfirm={onConfirm}
            >
                Disable meter
            </ConfirmButton>,
        );

        fireEvent.click(screen.getByRole('button', { name: 'Disable meter' }));
        expect(screen.getByRole('alertdialog')).toBeTruthy();
        fireEvent.click(screen.getByRole('button', { name: 'Disable' }));
        expect(onConfirm).toHaveBeenCalledOnce();
    });

    it('stays open with disabled buttons while processing', () => {
        render(
            <ConfirmButton
                title="Disable this meter?"
                description="Recording stops."
                confirmLabel="Disable"
                processing
                onConfirm={() => {}}
            >
                Disable meter
            </ConfirmButton>,
        );
        const busy = screen.getByRole('button', { name: 'Working…' });

        expect(busy.hasAttribute('disabled')).toBe(true);
        expect(busy.getAttribute('aria-busy')).toBe('true');
        expect(
            screen
                .getByRole('button', { name: 'Cancel' })
                .hasAttribute('disabled'),
        ).toBe(true);
        expect(
            screen
                .getByRole('button', { name: 'Disable meter', hidden: true })
                .hasAttribute('disabled'),
        ).toBe(true);
    });
});

describe('ShopTime', () => {
    it('shows the time of day in the shop zone', () => {
        render(<ShopTime ms={NOW} tz={TZ} />);
        const time = document.querySelector('time');

        expect(time?.textContent).toContain('2:07:32 PM');
        expect(time?.getAttribute('datetime')).toBe(
            new Date(NOW).toISOString(),
        );
    });
});
