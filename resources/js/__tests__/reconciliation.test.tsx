import { cleanup, render, screen, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import ReconciliationIndex from '@/pages/Reconciliation/Index';
import ReconciliationMachine from '@/pages/Reconciliation/Machine';
import type { MachineRow, TimelineEntry, TogetherShift } from '@/types';

// Machine use with no shift open, compared like a shift's and kept apart from it (011 US2).

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@inertiajs/react', () => ({
    Link: ({ href, children }: { href: string; children: ReactNode }) => (
        <a href={href}>{children}</a>
    ),
    router: { get: () => undefined },
    usePage: () => ({
        props: { currentShop: { id: 'shop-1', time_zone: 'Asia/Manila' } },
    }),
}));

afterEach(cleanup);

const machine = {
    id: 'm-1',
    name: 'Washer 1',
    kind: 'washer' as const,
    active: true,
};

const row: MachineRow = {
    machine,
    sold: 1,
    voided: 0,
    voided_after_close: false,
    pending: 0,
    counted: 2,
    counted_low: 2,
    at_least: false,
    counted_label: '2 counted',
    uncertain_cycles: 0,
    in_grace: 0,
    unrecognised: 0,
    unrecognised_ms: [],
    verdict: 'more_counted',
    by: 1,
    verdict_label: '1 more counted than sold',
    causes_label: null,
    stretches: [],
    href: '/machines/m-1/reconciliation',
};

const days = {
    kind: 'days' as const,
    from: '2026-12-01',
    to: '2026-12-01',
    attendant: null,
};

const index = (no_shift: MachineRow[], together: TogetherShift[] = []) =>
    render(
        <ReconciliationIndex
            period={days}
            attendants={[]}
            rows={[]}
            shop_stretches={[]}
            no_shift={no_shift}
            totals={{
                sold: 1,
                counted: 2,
                at_least: false,
                by_verdict: {
                    not_metered: 0,
                    not_validated: 0,
                    more_counted: no_shift.length,
                    cannot_check: 0,
                    more_sold: 0,
                    uncertain: 0,
                    matches: 0,
                },
            }}
            open={false}
            together={together}
            shop_id="shop-1"
            grace_minutes={15}
        />,
    );

describe('Reconciliation/Index', () => {
    it('f011 AS2-3 compares sold and counted with no shift open', () => {
        index([row]);

        const apart = within(
            screen.getByRole('region', { name: 'With no shift open' }),
        );
        expect(apart.getAllByText('1 more counted than sold')).toHaveLength(1);
        expect(apart.getByRole('cell', { name: /^(Sold)? ?1$/ })).toBeTruthy();
        expect(apart.getByRole('cell', { name: /2 counted$/ })).toBeTruthy();
        expect(screen.queryByText(/No machine sales or cycles/)).toBeNull();
    });

    it('has no such section when nothing happened outside the shifts', () => {
        index([]);

        expect(screen.queryByText('With no shift open')).toBeNull();
        expect(
            screen.getByText('No machine sales or cycles in this period.'),
        ).toBeTruthy();
        expect(screen.queryByText(/Counted together/)).toBeNull();
    });

    it('f013 AS6-7 names the shift counted together with this one', () => {
        const opened_ms = Date.UTC(2026, 11, 1, 1);
        index(
            [],
            [{ id: 'shift-2', attendant: 'jun', opened_ms, closed_ms: null }],
        );

        const other = screen.getByRole('link', { name: "jun's shift" });
        expect(other.getAttribute('href')).toBe('/shifts/shift-2');
        expect(other.parentElement?.textContent).toBe(
            "Counted together with jun's shift",
        );
    });
});

describe('Reconciliation/Machine', () => {
    it('f011 AS2-3 marks what no shift owns', () => {
        const cycle = (started_ms: number, no_shift?: true): TimelineEntry => ({
            kind: 'cycle',
            started_ms,
            ended_ms: started_ms + 1_800_000,
            status: 'complete',
            flags: [],
            flags_label: null,
            in_grace: false,
            no_shift,
        });
        const at = Date.UTC(2026, 11, 1, 1);
        render(
            <ReconciliationMachine
                period={days}
                machine={machine}
                row={null}
                no_shift={row}
                shop_stretches={[]}
                entries={[cycle(at), cycle(at + 3_600_000, true)]}
                open={false}
                together={[]}
                shop_id="shop-1"
                grace_minutes={15}
            />,
        );

        const items = screen.getAllByRole('listitem');
        expect(items.map((i) => i.textContent?.includes('No shift'))).toEqual([
            false,
            true,
        ]);
        expect(screen.getByText('1 sold, 2 counted')).toBeTruthy();
        expect(screen.getByText('With no shift open')).toBeTruthy();
    });
});
