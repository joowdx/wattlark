import { cleanup, render, screen, within } from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import QueueChecks from '@/components/QueueChecks';
import type { CheckRow } from '@/types';

// Steps of the queue that the owner should look at, in the words of 014 contracts/owner-web.md.

vi.mock('@inertiajs/react', () => ({
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
}));

const at = (time: string) => Date.parse(`2026-01-15T${time}:00+08:00`);
const show = (...checks: CheckRow[]) =>
    render(<QueueChecks checks={checks} tz="Asia/Manila" />);
const lines = () =>
    screen
        .getAllByRole('listitem')
        .map((line) => line.textContent?.replaceAll(/\s+/g, ' '));

afterEach(cleanup);

describe('steps to check', () => {
    it('f014 AS6-4 a wash that two tablets marked counts once, and says for which machine', () => {
        const twice = {
            order_id: 'o27',
            number: 27,
            what: 'put_in_twice',
            kind: 'washer',
            no: null,
            machine: 'Washer 2',
            by: 'Jun',
            at_ms: at('14:02'),
        } as const;
        show(twice, { ...twice, kind: 'dryer', no: 2 });
        expect(lines()).toEqual([
            'Two tablets marked the wash of 27. It counts once, for Washer 2 (Jun, 2:02 PM).',
            'Two tablets marked dry 2 of 27. It counts once, for Washer 2 (Jun, 2:02 PM).',
        ]);
    });

    it('f014 AS6-5 a step that came too late is told', () => {
        show(
            {
                order_id: 'o27',
                number: 27,
                what: 'released_twice',
                by: 'Ana',
                at_ms: at('17:40'),
            },
            { order_id: 'o28', number: 28, what: 'late_step' },
        );
        expect(lines()).toEqual([
            '27 was released twice. The first counts (Ana, 5:40 PM).',
            'A step of 28 came too late and had no effect.',
        ]);
    });

    it('f014 AS8-12 an order paid twice says which money counts', () => {
        show({
            order_id: 'o27',
            number: 27,
            what: 'paid_twice',
            amount: { minor: 14_000, text: '₱140.00' },
            by: 'Jun',
            at_ms: at('14:02'),
        });
        expect(lines()).toEqual([
            "27 was paid twice. Jun's ₱140.00 of 2:02 PM counts. Undo the wrong one.",
        ]);
    });

    it('f014 AS6-4 each line leads to its order, under a heading with how many there are', () => {
        show(
            { order_id: 'o27', number: 27, what: 'late_step' },
            { order_id: 'o28', number: 28, what: 'late_step' },
        );
        const part = screen.getByRole('region', { name: 'To check (2)' });
        const links = within(part).getAllByRole('link');
        expect(links.map((link) => link.getAttribute('href'))).toEqual([
            '/orders/o27',
            '/orders/o28',
        ]);
    });

    it('f014 AS6-4 nothing is shown when there is nothing to check', () => {
        expect(show().container.textContent).toBe('');
    });
});
