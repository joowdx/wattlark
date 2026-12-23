import { cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import StockShow from '@/pages/Stock/Show';
import type { ShopSummary, StockEntryRow, StockReport } from '@/types';

// One product's entries (010 AS6-2): each shows its reason or note.

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@/components/SalesNav', () => ({ default: () => null }));

vi.mock('@inertiajs/react', () => ({
    Link: ({ children }: { children: ReactNode }) => <a>{children}</a>,
    router: {},
    useForm: () => ({ data: {}, errors: {}, processing: false }),
}));

afterEach(cleanup);

const zero = { minor: 0, text: '₱0.00' };

const report: StockReport = {
    opening: 0,
    closing: 0,
    by_type: {},
    missing: 0,
    missing_value: zero,
    surplus: 0,
    surplus_value: zero,
};

function show(entry: Partial<StockEntryRow['entry']>) {
    const row: StockEntryRow = {
        entry: {
            id: 'entry-1',
            item_id: 'item-1',
            type: 'stock_in',
            delta: 48,
            counted: null,
            expected: null,
            reason: null,
            note: null,
            reverses_id: null,
            sale_id: null,
            void_decision_id: null,
            ts_ms: 1_765_000_000_000,
            ...entry,
        },
        recorded_by: 'ana',
        device: null,
        reversed: false,
        reversible: false,
    };
    render(
        <StockShow
            shop={{ id: 'shop-1', time_zone: 'Asia/Manila' } as ShopSummary}
            item={{ id: 'item-1', name: 'Detergent', unit: 'sachet' }}
            filters={{ from: null, to: null }}
            fields={{}}
            report={report}
            entries={[row]}
        />,
    );
}

describe('a stock entry', () => {
    it('shows the note of a delivery', () => {
        show({ note: 'DR 1234' });
        expect(screen.getByText('DR 1234')).toBeTruthy();
    });

    it('shows the note of a count after its figures', () => {
        show({
            type: 'count',
            delta: -2,
            counted: 69,
            expected: 71,
            note: 'top shelf',
        });
        expect(
            screen.getByText('counted 69 of 71 expected · top shelf'),
        ).toBeTruthy();
    });

    it('shows the reason of a write-off without a note', () => {
        show({ type: 'write_off', delta: -1, reason: 'damaged' });
        expect(screen.getByText('Damaged')).toBeTruthy();
    });
});
