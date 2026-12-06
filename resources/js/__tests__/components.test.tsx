import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import ConfirmButton from '@/components/ConfirmButton';
import FormError from '@/components/FormError';
import MachineCard, { STRIP_SECONDS } from '@/components/MachineCard';
import MachineStatusBadge from '@/components/MachineStatusBadge';
import { ShopTime } from '@/components/ShopTime';

// The shared pieces of the owner screens (T077): the machine card and its gap border, the
// confirm step, the form's refusal line and shop time.

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        props: {
            labels: {
                causes: {
                    plug_unreachable: 'Plug not answering on the network',
                },
                kinds: {},
                states: { gap: 'Not recording', recording: 'Recording' },
                statuses: {
                    running: 'Running',
                    finished: 'Finished',
                    idle: 'Idle',
                    offline: 'Offline',
                    no_reading: 'No reading',
                    connecting: 'Connecting',
                    switched_off: 'Switched off',
                    disabled: 'Disabled',
                    no_plug: 'No plug',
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
    it('shows a recording machine with its 60-second strip', () => {
        render(
            <MachineCard
                name="Washer 1"
                state="recording"
                watts={1234}
                volts={230.4}
                amps={5.4}
                ageMs={1500}
                nowMs={NOW}
                tz={TZ}
                strip={strip([10, 11])}
            />,
        );
        const card = screen.getByRole('article', { name: 'Washer 1' });

        expect(card.dataset.state).toBe('recording');
        expect(card.className).not.toContain('border-destructive');
        expect(card.textContent).toContain('Recording');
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
                state="recording"
                watts={300}
                nowMs={NOW}
                tz={TZ}
                strip={values}
            />,
        );
        const bars = screen
            .getByRole('article', { name: 'Dryer 1' })
            .querySelectorAll<HTMLElement>('[data-strip] > span');

        expect(bars[59].style.height).toBe('max(1px, 60%)');
        expect(bars[0].style.height).toBe('max(1px, 0.6%)');
    });

    it('marks a gap with its cause and since', () => {
        render(
            <MachineCard
                name="Dryer"
                state="gap"
                watts={null}
                cause="plug_unreachable"
                sinceMs={NOW - 125_000}
                nowMs={NOW}
                tz={TZ}
                strip={strip([])}
            />,
        );
        const card = screen.getByRole('article', { name: 'Dryer' });

        expect(card.className).toContain('border-destructive');
        expect(card.textContent).toContain('Not recording');
        expect(card.textContent).toContain('No reading');
        expect(card.textContent).toContain('Plug not answering on the network');
        expect(card.textContent).toContain('Since');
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
        no_plug: 'No plug',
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
                    _code: 'device_assigned_elsewhere',
                    _form: 'This plug is assigned to another machine.',
                }}
            />,
        );
        const alert = screen.getByRole('alert');

        expect(alert.dataset.code).toBe('device_assigned_elsewhere');
        expect(alert.textContent).toBe(
            'This plug is assigned to another machine.',
        );
    });
});

describe('ConfirmButton', () => {
    it('asks first, then confirms', () => {
        const onConfirm = vi.fn();
        render(
            <ConfirmButton
                title="Disable this plug?"
                description="Recording stops."
                confirmLabel="Disable"
                onConfirm={onConfirm}
            >
                Disable plug
            </ConfirmButton>,
        );

        fireEvent.click(screen.getByRole('button', { name: 'Disable plug' }));
        expect(screen.getByRole('alertdialog')).toBeTruthy();
        fireEvent.click(screen.getByRole('button', { name: 'Disable' }));
        expect(onConfirm).toHaveBeenCalledOnce();
    });

    it('stays open with disabled buttons while processing', () => {
        render(
            <ConfirmButton
                title="Disable this plug?"
                description="Recording stops."
                confirmLabel="Disable"
                processing
                onConfirm={() => {}}
            >
                Disable plug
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
                .getByRole('button', { name: 'Disable plug', hidden: true })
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
