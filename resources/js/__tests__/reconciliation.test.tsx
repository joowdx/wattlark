import { cleanup, render, screen, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import ReconciliationIndex from '@/pages/Reconciliation/Index';
import ReconciliationMachine from '@/pages/Reconciliation/Machine';
import type {
    MachineRow,
    SoldLoads,
    TimelineEntry,
    TogetherShift,
} from '@/types';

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
    owed: 0,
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
    hint_label: null,
    stretches: [],
    href: '/machines/m-1/reconciliation',
};

const days = {
    kind: 'days' as const,
    from: '2026-12-01',
    to: '2026-12-01',
    attendant: null,
};

const none: SoldLoads = { waiting: { washes: 0, dries: 0 }, not_done: [] };

const index = (
    no_shift: MachineRow[],
    together: TogetherShift[] = [],
    loads: SoldLoads = none,
) =>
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
            loads={loads}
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

describe('Reconciliation/Index, the loads sold', () => {
    const at = Date.UTC(2026, 11, 1, 6, 5);

    it('f014 AS4-3 says how many wait, apart from the machines', () => {
        index([row], [], { ...none, waiting: { washes: 2, dries: 1 } });

        const apart = screen.getByRole('region', { name: 'Not in a machine' });
        expect(apart.textContent).toContain(
            'Sold and waiting: 2 washes, 1 dry',
        );
        expect(within(apart).queryByRole('listitem')).toBeNull();
    });

    it('f014 AS4-3 leaves out the kind with none, and all of it when nothing waits', () => {
        index([], [], { ...none, waiting: { washes: 0, dries: 2 } });
        expect(screen.getByText('Sold and waiting: 2 dries')).toBeTruthy();

        cleanup();
        index([]);
        expect(screen.queryByText('Not in a machine')).toBeNull();
    });

    it('f014 AS4-4 says that a load may have been started without being marked', () => {
        const hint = 'A sold load may have been started without being marked.';
        index([
            {
                ...row,
                causes_label: 'a possible unpaid run',
                hint_label: hint,
            },
        ]);

        expect(screen.getByText('1 more counted than sold')).toBeTruthy();
        expect(screen.getByText('a possible unpaid run')).toBeTruthy();
        expect(screen.getByText(hint)).toBeTruthy();
    });

    it('f014 AS4-7 lists what was not done with its reason and who said it', () => {
        const dry = {
            order_id: 'o-27',
            number: 27,
            kind: 'dryer' as const,
            reason: 'Taken home wet',
            attendant: 'ana',
            ts_ms: at,
        };
        index([], [], { ...none, not_done: [dry] });

        const item = screen.getByRole('listitem').textContent;
        expect(item).toContain('Not done: 27, Dry');
        expect(item).toContain('Taken home wet, by ana, ');
    });

    it('f014 AS4-9 says beside the sold count how many are not paid yet', () => {
        index([{ ...row, sold: 3, owed: 2 }]);

        expect(
            screen.getByRole('cell', { name: /3 ?2 not paid yet$/ }),
        ).toBeTruthy();
    });
});

describe('Reconciliation/Machine', () => {
    it('f014 AS4-8 lists the loads put in, those voided and those not paid', () => {
        const load = (
            number: number,
            more: Partial<Extract<TimelineEntry, { kind: 'put_in' }>> = {},
        ): TimelineEntry => ({
            kind: 'put_in',
            ts_ms: Date.UTC(2026, 11, 1, 1) + number,
            attendant: 'ana',
            number,
            item: 'Wash',
            state: 'recorded',
            state_label: 'Recorded',
            owed: false,
            ...more,
        });
        render(
            <ReconciliationMachine
                period={days}
                machine={machine}
                row={{ ...row, owed: 1 }}
                no_shift={null}
                shop_stretches={[]}
                entries={[
                    load(27),
                    load(28, { state: 'voided', state_label: 'Voided' }),
                    load(29, { owed: true }),
                ]}
                open={false}
                together={[]}
                shop_id="shop-1"
                grace_minutes={15}
            />,
        );

        const [plain, voided, owed] = screen
            .getAllByRole('listitem')
            .map((i) => i.textContent);
        expect(plain).toContain('Put in: 27, Wash, by ana');
        expect(plain).not.toMatch(/Recorded|Voided|Not paid/);
        expect(voided).toContain('Voided');
        expect(owed).toContain('Not paid');
        expect(screen.getByText('1 not paid yet')).toBeTruthy();
    });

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
