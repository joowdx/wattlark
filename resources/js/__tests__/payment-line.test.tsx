import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import SaleList from '@/components/SaleList';
import type { PhotoState, Sale, TakenPayment, VoidInfo } from '@/types';
import { resetWeb, web } from './inertiaPayments';
import { PAID, peso, taken } from './takenPayments';

// The payments of a sale, wherever a sale is shown (026 US7), with what 014 US8 and 015 US8 ask of
// them.

vi.mock('@inertiajs/react', () => import('./inertiaPayments'));

afterEach(() => {
    cleanup();
    resetWeb();
});

const HOUR = 3_600_000;
const sale = (payments: TakenPayment[], more: Partial<Sale> = {}): Sale => ({
    id: 'sale1',
    order: null,
    name: null,
    ts_ms: PAID - 3 * HOUR,
    arrived_ms: PAID - 3 * HOUR,
    time_certain: true,
    recorded_by: 'jun',
    by_owner: false,
    place: null,
    device: null,
    total: peso(14_000),
    lines: [],
    state: 'recorded',
    voids: [],
    can_request_void: false,
    owed: false,
    payments,
    photo_changes: [],
    ...more,
});
const show = (payments: TakenPayment[], more?: Partial<Sale>) =>
    render(<SaleList sales={[sale(payments, more)]} tz="Asia/Manila" />);
const lines = () =>
    within(screen.getByRole('list', { name: 'Payments' })).getAllByRole(
        'button',
    );
const sheet = () => within(screen.getByRole('dialog'));
const asked = (decided: boolean): VoidInfo => ({
    id: 'u1',
    reason: 'Wrong order',
    requested_by: 'ana',
    device: null,
    requested_ms: PAID,
    arrived_ms: PAID,
    time_certain: true,
    decision: decided
        ? { outcome: 'approve', note: null, by: 'liza', ts_ms: PAID }
        : null,
    after_close: false,
});

describe('a payment in one line', () => {
    it('f026 AS7-1 says how, when and the reference, one line for each', () => {
        show([
            taken({ photo: 'here', photo_url: '/payments/p1/photo' }),
            taken({ id: 'p2', method: null, reference: null }),
        ]);

        expect(lines().map((line) => line.textContent)).toEqual([
            'Paid by GCash, 10:32 AM · 204615',
            'Paid in cash, 10:32 AM',
        ]);
        expect(lines()[0].querySelector('img')?.getAttribute('src')).toBe(
            '/payments/p1/photo',
        );
    });

    it('f026 AS7-2 opens the payment, with nothing to step to', () => {
        show([taken({ photo: 'here', photo_url: '/payments/p1/photo' })]);
        fireEvent.click(lines()[0]);

        expect(sheet().getByRole('heading', { level: 2 }).textContent).toBe(
            '₱140.00 GCash',
        );
        expect(sheet().getByRole('img').getAttribute('src')).toBe(
            '/payments/p1/photo',
        );
        expect(sheet().queryByRole('button', { name: 'Next' })).toBeNull();

        fireEvent.click(sheet().getByRole('checkbox', { name: /^Received/ }));
        expect(web.sent[0]).toMatchObject({
            url: '/payments-taken/p1/received',
            data: { received: true },
        });
        expect(sheet().getByText(/^liza,/)).toBeTruthy();
    });

    it('f026 AS7-3 names who took it only when it was someone else', () => {
        show([taken({ by: 'jun' })]);
        expect(lines()[0].textContent).not.toContain('jun');
        cleanup();

        show([taken({ by: 'ana', taken_by_other: true })]);
        expect(lines()[0].textContent).toContain('taken by ana');
    });

    it.each<[string, Partial<TakenPayment>]>([
        ['Undone', { state: 'undone' }],
        ['Sale voided', { state: 'voided' }],
        ['Second payment, not counted', { state: 'double' }],
        ['Asked to undo', { undos: [asked(false)] }],
    ])('f026 AS7-4 says it on the line: %s', (words, more) => {
        show([taken(more)]);
        expect(within(lines()[0]).getByText(words)).toBeTruthy();
    });

    it('f026 AS7-5 says only "Cash" of cash that was paid at once', () => {
        show([taken({ later: false, method: null, reference: null })]);
        expect(screen.getByText('Cash')).toBeTruthy();
        expect(screen.queryByRole('list', { name: 'Payments' })).toBeNull();
    });
});

describe('a sale that was to be paid later', () => {
    it('f014 AS8-7 says that it is not paid, or when, by whom and how it was', () => {
        show([], { owed: true });
        expect(screen.getByText('Not paid')).toBeTruthy();
        cleanup();

        show([
            taken({
                method: null,
                reference: null,
                by: 'ana',
                taken_by_other: true,
            }),
        ]);
        expect(screen.getByText('Paid later')).toBeTruthy();
        expect(lines()[0].textContent).toBe(
            'Paid in cash, 10:32 AM · taken by ana',
        );
    });

    it('f014 AS8-11 takes a payment back with a reason, and keeps it in sight', () => {
        show([taken({ can_undo: true })]);
        fireEvent.click(lines()[0]);
        fireEvent.click(sheet().getByRole('button', { name: 'Undo payment' }));
        const reason = screen.getByLabelText('Reason');
        fireEvent.change(reason, { target: { value: 'Wrong order' } });
        fireEvent.submit(reason.closest('form')!);
        expect(web.sent.at(-1)).toMatchObject({
            url: '/payments/p1/undo',
            data: { reason: 'Wrong order' },
        });
        cleanup();

        show([taken({ state: 'undone', undos: [asked(true)] })]);
        expect(lines()[0].textContent).toContain('Undone');
        fireEvent.click(lines()[0]);
        expect(screen.getByRole('dialog').textContent).toContain(
            'ana asked to undo the payment: “Wrong order”',
        );
        expect(
            sheet().queryByRole('button', { name: 'Undo payment' }),
        ).toBeNull();
    });
});

describe('the marks of a payment', () => {
    it.each<[string, string, Partial<TakenPayment>]>([
        ['f015 AS8-8', 'Typed, no photo', { ref_source: 'typed' }],
        [
            'f015 AS8-5',
            'Receipt says ₱104.00',
            { doubts: [{ short: 'Receipt says ₱104.00', text: 'Both.' }] },
        ],
        ['f015 AS7-2', 'Made with old details', { old_details: true }],
        ['f015 AS9-8', 'Made with a deleted method', { deleted_method: true }],
        ['f026 AS1-7', 'Arrived 1:05 PM', { arrived_ms: PAID + 153 * 60_000 }],
    ])('%s says on the line: %s', (_, words, more) => {
        show([taken(more)]);
        expect(within(lines()[0]).getByText(words)).toBeTruthy();
    });

    it.each<[PhotoState, string]>([
        ['waiting', 'Photo not arrived yet'],
        ['missing', 'Photo missing'],
    ])('f015 AS8-8 says that a photo is %s', (photo, words) => {
        show([taken({ photo })]);
        expect(within(lines()[0]).getByText(words)).toBeTruthy();
    });
});
