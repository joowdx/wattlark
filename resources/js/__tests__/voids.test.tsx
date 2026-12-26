import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { RequestVoid, VoidNote } from '@/components/SaleVoid';
import VoidRequests from '@/pages/VoidRequests';
import type { PaymentInfo, Sale, VoidRequestRow } from '@/types';

// Voids (003 T065): the sale shows who asked and the answer, a request carries its reason, and the
// owner's two answers post the outcome.

const state = vi.hoisted(() => ({
    posted: [] as { url: string; body: Record<string, unknown> }[],
}));

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@inertiajs/react', async () => {
    const React = await import('react');

    return {
        Form: ({
            action,
            children,
        }: {
            action: string;
            children: (state: object) => ReactNode;
        }) => (
            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    const body = new FormData(e.currentTarget);
                    state.posted.push({
                        url: action,
                        body: Object.fromEntries(body),
                    });
                }}
            >
                {children({ errors: {}, processing: false })}
            </form>
        ),
        Link: ({ children }: { children: ReactNode }) => <a>{children}</a>,
        usePage: () => ({
            props: {
                role: 'owner',
                pendingVoids: 1,
                currentShop: { id: 'shop-1', time_zone: 'Asia/Manila' },
            },
            flash: {},
        }),
        useForm: <T extends Record<string, unknown>>(initial: T) => {
            const [data, setAll] = React.useState(initial);
            const transform = React.useRef(
                (d: T) => d as Record<string, unknown>,
            );

            return {
                data,
                errors: {},
                processing: false,
                setData: (key: keyof T, value: unknown) =>
                    setAll((d) => ({ ...d, [key]: value })),
                transform: (fn: (d: T) => Record<string, unknown>) => {
                    transform.current = fn;
                },
                post: (url: string) =>
                    state.posted.push({ url, body: transform.current(data) }),
                reset: () => setAll(initial),
            };
        },
    };
});

afterEach(() => {
    cleanup();
    state.posted = [];
});

const money = (minor: number) => ({ minor, text: `₱${minor / 100}.00` });

const sale: Sale = {
    order: null,
    name: null,
    id: 'sale-1',
    ts_ms: 1_765_000_000_000,
    arrived_ms: 1_765_000_000_000,
    time_certain: true,
    recorded_by: 'ana',
    by_owner: false,
    place: { shift_id: 'shift-1', attendant: 'ana' },
    device: null,
    payment: 'cash',
    method: null,
    reference: null,
    ref_source: null,
    ref_read: null,
    photo: 'none',
    receipt_amount: null,
    old_details: false,
    deleted_method: false,
    total: money(6_000),
    lines: [
        {
            item_name: 'Wash',
            item_kind: 'washer',
            icon: null,
            colour: null,
            quantity: 1,
            unit_price: money(6_000),
            line_total: money(6_000),
            no_photo: null,
            photos: [],
            parts: [],
            add_ons: [],
        },
    ],
    state: 'void_pending',
    voids: [],
    can_request_void: true,
    owed: false,
    payments: [],
    photo_changes: [],
};

const request = (decided: boolean): VoidRequestRow => ({
    id: decided ? 'req-2' : 'req-1',
    reason: 'wrong item',
    requested_by: 'ana',
    device: null,
    requested_ms: sale.ts_ms,
    arrived_ms: sale.ts_ms,
    time_certain: true,
    decision: decided
        ? { outcome: 'reject', note: 'It was a wash.', by: 'owner', ts_ms: 1 }
        : null,
    after_close: false,
    payment: null,
    sale,
    shift_id: 'shift-1',
});

describe('voids', () => {
    it('shows the reason and the answer with its note', () => {
        render(<VoidNote info={request(true)} />);
        expect(screen.getByText(/ana asked to void it/)).toBeTruthy();
        expect(
            screen.getByText(/Rejected by owner: “It was a wash.”/),
        ).toBeTruthy();
    });

    it('sends a request with its reason', () => {
        render(<RequestVoid sale={sale} owner={false} />);
        fireEvent.click(screen.getByRole('button', { name: 'Request void' }));
        fireEvent.change(screen.getByLabelText('Reason'), {
            target: { value: 'rang up twice' },
        });
        fireEvent.click(screen.getByRole('button', { name: 'Send request' }));
        expect(state.posted).toEqual([
            {
                url: '/sales/sale-1/voids',
                body: { reason: 'rang up twice' },
            },
        ]);
    });

    it('lets the owner approve or reject a waiting request', () => {
        render(<VoidRequests requests={[request(false), request(true)]} />);
        expect(screen.getByText('Answered')).toBeTruthy();
        fireEvent.change(screen.getByLabelText('Note (optional)'), {
            target: { value: 'ok' },
        });
        fireEvent.click(screen.getByRole('button', { name: 'Reject' }));
        fireEvent.click(screen.getByRole('button', { name: 'Approve void' }));
        expect(state.posted).toEqual([
            {
                url: '/voids/req-1/decision',
                body: { outcome: 'reject', note: 'ok' },
            },
            {
                url: '/voids/req-1/decision',
                body: { outcome: 'approve', note: 'ok' },
            },
        ]);
    });

    it('f014 AS8-11 shows a payment to undo beside the voids, with its own answers', () => {
        const payment: PaymentInfo = {
            ...sale,
            id: 'pay-1',
            by: 'ben',
            amount: money(6_000),
            state: 'counts',
            undos: [],
            can_undo: false,
        };
        const undo = (decided: boolean): VoidRequestRow => ({
            ...request(decided),
            reason: 'wrong order',
            payment,
            sale: {
                ...sale,
                payment: 'later',
                order: { id: 'o', number: 27, name: 'Mira' },
                name: null,
            },
        });
        render(<VoidRequests requests={[undo(false), undo(true)]} />);

        const [waiting, answered] = screen.getAllByRole('listitem');
        expect(waiting.textContent).toContain('Order 27 · Mira · Wash');
        expect(waiting.textContent).toMatch(/Paid ₱60\.00, Cash, .*ben/);
        expect(waiting.textContent).toContain('ana asked to undo the payment');
        expect(answered.textContent).toContain(
            'ana asked to undo the payment: “wrong order”',
        );
        fireEvent.click(screen.getByRole('button', { name: 'Undo payment' }));
        expect(state.posted).toEqual([
            {
                url: '/undos/req-1/decision',
                body: { outcome: 'approve', note: '' },
            },
        ]);
    });
});
