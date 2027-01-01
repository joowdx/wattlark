import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
    within,
} from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Payments from '@/pages/Payments/Index';
import type { PaymentFilters, PhotoState, TakenPayment } from '@/types';
import { resetWeb, web } from './inertiaPayments';
import { PAID, peso, taken } from './takenPayments';

// The owner's page of payments (026 US1 to US6, contracts/owner-web.md "Props of the page").

vi.mock('@inertiajs/react', () => import('./inertiaPayments'));

afterEach(() => {
    cleanup();
    vi.useRealTimers();
    resetWeb();
});

const DAY = 86_400_000;
const NONE: PaymentFilters = {
    from: null,
    to: null,
    method: null,
    show: null,
    number: null,
    shift: null,
    day: null,
    owner: null,
    of: null,
    attendant: null,
};
type Props = ComponentProps<typeof Payments>;
const page = (rows: TakenPayment[], more: Partial<Props> = {}) => (
    <Payments
        payments={{ data: rows }}
        totals={{
            cash: peso(9_000),
            methods: [{ id: 'm-gcash', name: 'GCash', total: peso(28_000) }],
            count: rows.length,
            open: { count: 3, total: peso(42_000) },
            look: 2,
        }}
        filters={NONE}
        methods={[{ id: 'm-gcash', name: 'GCash' }]}
        within={null}
        {...more}
    />
);
const show = (rows: TakenPayment[], more?: Partial<Props>) =>
    render(page(rows, more));
const filtered = (more: Partial<PaymentFilters>) => ({
    filters: { ...NONE, ...more },
});
const row = (name: string) =>
    within(screen.getByRole('button', { name }).closest('tr')!);
const open = (name = 'Order 17, Nilo') =>
    fireEvent.click(screen.getByRole('button', { name }));
const sheet = () => within(screen.getByRole('dialog'));
const fact = (name: string) =>
    sheet().queryByText(name, { selector: 'dt' })?.nextElementSibling
        ?.textContent;
const type = (number: string) =>
    fireEvent.change(screen.getByLabelText('Find a number'), {
        target: { value: number },
    });
const tick = (name = 'Order 17, Nilo') =>
    screen.getByRole('checkbox', { name: `Received, ${name}` });

describe('the list of payments', () => {
    it('f026 AS1-1 stands under one heading for each day, with its note and reference', () => {
        const first = [
            taken({ ref_source: 'typed' }),
            taken({ id: 'p2', name: 'Soap', ts_ms: PAID - DAY }),
        ];
        const { rerender } = show(first);
        rerender(
            page([
                ...first,
                taken({ id: 'p3', name: 'Bag', ts_ms: PAID - DAY - 60_000 }),
                taken({ id: 'p4', name: 'Dryer', ts_ms: PAID - 2 * DAY }),
            ]),
        );

        expect(
            screen
                .getAllByRole('rowheader')
                .map((day) => day.firstChild?.firstChild?.textContent),
        ).toEqual([
            'Today, Sunday, December 27',
            'Yesterday, Saturday, December 26',
            'Friday, December 25',
        ]);
        const nilos = row('Order 17, Nilo');
        expect(nilos.getByText('Typed, no photo')).toBeTruthy();
        expect(nilos.getByText('204615').closest('td')?.textContent).toBe(
            'GCash204615',
        );
        expect(nilos.getByText('₱140.00')).toBeTruthy();
    });

    it('f026 AS1-3 is narrowed by what is picked, in the address', () => {
        // The calendar opens on the month of today.
        vi.setSystemTime(PAID);
        show(
            [taken()],
            filtered({ shift: 'sh1', method: 'm-gcash', show: 'look' }),
        );
        fireEvent.click(
            screen.getByRole('radio', { name: 'Not received (3)' }),
        );
        expect(web.sent.at(-1)?.url).toBe(
            '/shops/s1/payments/taken?method=m-gcash&show=open&shift=sh1',
        );

        fireEvent.click(screen.getByLabelText(/^From/));
        fireEvent.click(
            screen.getByRole('button', { name: /December 15th, 2026/ }),
        );
        expect(web.sent.at(-1)?.url).toBe(
            '/shops/s1/payments/taken?from=2026-12-15&method=m-gcash&show=look',
        );
    });

    it('f026 AS1-3 says that it has the last seven days, and why a date was refused', () => {
        show([taken()], { fields: { to: 'This day is before the first.' } });
        expect(screen.getByLabelText(/^From/).textContent).toBe('Last 7 days');
        expect(screen.getByLabelText(/^To/).getAttribute('aria-invalid')).toBe(
            'true',
        );
        expect(screen.getByText('This day is before the first.')).toBeTruthy();
    });

    it.each<[TakenPayment['state'], string]>([
        ['undone', 'Undone'],
        ['voided', 'Sale voided'],
        ['double', 'Second payment, not counted'],
    ])('f026 AS1-5 strikes out one that is %s', (state, words) => {
        show([taken({ state })]);
        expect(row('Order 17, Nilo').getByText(words)).toBeTruthy();
        expect(screen.getByText('₱140.00').className).toContain('line-through');
    });

    it('f026 AS1-6 says whose shift it is of, its total at closing, and has a way out', () => {
        show([taken()], {
            ...filtered({ shift: 'sh1', method: 'm-gcash' }),
            within: { attendant: 'ana', at_closing: peso(14_000) },
        });
        expect(
            screen.getByText(
                "In ana's shift. The total was ₱140.00 at closing.",
            ),
        ).toBeTruthy();
        expect(
            screen
                .getByRole('link', { name: 'All payments' })
                .getAttribute('href'),
        ).toBe('/shops/s1/payments/taken');
        cleanup();

        show([taken()], {
            ...filtered({ of: 'shifts', method: 'm-gcash' }),
            within: { attendant: null, at_closing: peso(28_000) },
        });
        expect(screen.getByText('In all shifts.')).toBeTruthy();
    });

    it('f026 AS1-8 says when there is none', () => {
        show([]);
        expect(screen.getByText('No payments here.')).toBeTruthy();
        expect(screen.queryByRole('table')).toBeNull();
    });

    it('f026 AS1-11 says where it ends, or that older ones did not come', () => {
        const { rerender } = show([taken()]);
        expect(
            screen.getByText('No older payments in these days.'),
        ).toBeTruthy();

        web.nextPage = 'older';
        rerender(page([taken()]));
        expect(screen.queryByText(/^No older payments/)).toBeNull();

        act(() => {
            expect(web.params.onNetworkError?.(new Error())).toBe(false);
        });
        expect(
            screen.getByText('Older payments could not be loaded.'),
        ).toBeTruthy();
        fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(web.olderAsked).toBe(1);
    });
});

describe('an open payment', () => {
    it('f026 AS2-1 has all there is to know', () => {
        show([
            taken({
                photo: 'here',
                photo_url: '/payments/p1/photo',
                device: 'Counter tablet',
                receipt: {
                    amount: peso(14_000),
                    day: '2026-12-26',
                    time: '23:54',
                    reference: '1F70 0A3C 5521',
                    instapay: '204615',
                    account: '0917 555 0142',
                    account_name: 'LI*A S.',
                },
            }),
        ]);
        open();

        expect(sheet().getByRole('img').getAttribute('src')).toBe(
            '/payments/p1/photo',
        );
        expect(
            sheet().getByText('Order 17, Nilo. Sunday, December 27, 10:32 AM'),
        ).toBeTruthy();
        expect(fact('Reference')).toBe('204615');
        expect(fact('Account shown')).toBe('0917 555 0142');
        expect(fact('Sold')).toBe('1 × Standard Wash');
        expect(fact('Taken by')).toContain('Counter tablet');
        expect(fact('Amount')).toBe('₱140.00');
        expect(fact('Date and time')).toBe('Dec 26, 2026, 11:54 PM');
        expect(fact('Main reference')).toBe('1F70 0A3C 5521');
        expect(fact('InstaPay number')).toBe('204615');
        expect(fact('Paid to')).toBe('0917 555 0142, LI*A S.');
    });

    it('f026 AS2-2 leads to the one below and above, also to one not loaded yet', () => {
        const rows = [taken(), taken({ id: 'p2', name: 'Soap' })];
        web.nextPage = 'older';
        const { rerender } = show(rows);
        open();
        const next = () => sheet().getByRole('button', { name: 'Next' });
        fireEvent.click(next());
        expect(sheet().getByText(/^Soap\./)).toBeTruthy();
        expect(web.olderAsked).toBe(0);

        fireEvent.keyDown(next(), { key: 'ArrowRight' });
        expect(web.olderAsked).toBe(1);
        expect(sheet().getByText(/^Soap\./)).toBeTruthy();

        web.nextPage = null;
        rerender(page([...rows, taken({ id: 'p3', name: 'Bag' })]));
        expect(sheet().getByText(/^Bag\./)).toBeTruthy();
        expect(sheet().getByText('3 of 3')).toBeTruthy();
        expect(next().getAttribute('aria-disabled')).toBe('true');

        fireEvent.click(sheet().getByRole('button', { name: 'Previous' }));
        expect(sheet().getByText(/^Soap\./)).toBeTruthy();
    });

    it('f026 AS2-2 gives the focus back to the row that was open last', async () => {
        show([taken(), taken({ id: 'p2', name: 'Soap' })]);
        open();
        fireEvent.click(sheet().getByRole('button', { name: 'Next' }));
        fireEvent.click(sheet().getByRole('button', { name: 'Close' }));
        await waitFor(() =>
            expect(document.activeElement).toBe(
                screen.getByRole('button', { name: 'Soap' }),
            ),
        );
    });

    it('f026 AS2-3 says first what does not fit, with both values', () => {
        const text = 'The receipt says ₱400.00. The payment is ₱140.00.';
        show([taken({ doubts: [{ short: 'Receipt says ₱400.00', text }] })]);
        open();
        const said = sheet().getByText(text);
        const facts = sheet().getByText('Recorded');
        expect(
            said.compareDocumentPosition(facts) &
                Node.DOCUMENT_POSITION_FOLLOWING,
        ).toBeTruthy();
    });

    it.each<[PhotoState, string]>([
        ['none', 'No photo was taken.'],
        ['waiting', 'The photo has not arrived yet.'],
        ['missing', 'The photo is missing.'],
        ['erased', 'The photo was erased after 90 days.'],
    ])('f026 AS2-4 says why there is no photo: %s', (photo, words) => {
        show([taken({ photo })]);
        open();
        expect(sheet().getByText(words)).toBeTruthy();
    });

    it('f026 AS2-5 says that the number was typed, or what was read', () => {
        show([
            taken({ ref_source: 'typed' }),
            taken({
                id: 'p2',
                name: 'Soap',
                ref_source: 'corrected',
                ref_read: '204616',
            }),
        ]);
        open();
        expect(fact('Number was')).toBe('Typed');
        fireEvent.click(sheet().getByRole('button', { name: 'Next' }));
        expect(fact('Number was')).toBe('Corrected, read 204616');
    });

    it('f026 AS2-6 leads to its sale, and is undone where it can be', () => {
        show([
            taken({ sale_url: '/shifts/sh1', can_undo: true }),
            taken({ id: 'p2', name: 'Soap' }),
        ]);
        open();
        expect(
            sheet()
                .getByRole('link', { name: 'Go to the sale' })
                .getAttribute('href'),
        ).toBe('/shifts/sh1');

        fireEvent.click(sheet().getByRole('button', { name: 'Undo payment' }));
        const reason = screen.getByLabelText('Reason');
        fireEvent.change(reason, { target: { value: 'Wrong order' } });
        fireEvent.submit(reason.closest('form')!);
        expect(web.sent.at(-1)).toMatchObject({
            url: '/payments/p1/undo',
            data: { reason: 'Wrong order' },
            options: { only: ['totals', 'paymentsToCheck'] },
        });
        expect(sheet().getByText('Undone, not counted')).toBeTruthy();

        fireEvent.click(sheet().getByRole('button', { name: 'Next' }));
        expect(
            sheet().queryByRole('button', { name: 'Undo payment' }),
        ).toBeNull();
    });
});

describe('the tick for received', () => {
    it('f026 AS3-1 is there at once, in the list and in the open payment', () => {
        show([taken()]);
        fireEvent.click(tick());
        expect(tick().getAttribute('aria-checked')).toBe('true');
        expect(web.sent).toHaveLength(1);
        expect(web.sent[0]).toMatchObject({
            url: '/payments/taken/p1/received',
            data: { received: true },
        });

        open();
        const inSheet = sheet().getByRole('checkbox', { name: /^Received/ });
        expect(inSheet.getAttribute('aria-checked')).toBe('true');
        expect(sheet().getByText(/^liza,/)).toBeTruthy();
    });

    it('f026 AS3-4 is not there for cash', () => {
        show([taken({ method: null, reference: null })]);
        expect(screen.queryByRole('checkbox')).toBeNull();
        open();
        expect(sheet().queryByRole('checkbox')).toBeNull();
        expect(
            sheet().getByText('Cash is counted when the shift closes.'),
        ).toBeTruthy();
    });

    it('f026 AS3-7 goes back when it was not saved, and says so', () => {
        const failures = ['onError', 'onHttpException', 'onNetworkError'];

        for (const failure of failures as (
            'onError' | 'onHttpException' | 'onNetworkError'
        )[]) {
            cleanup();
            resetWeb();
            show([taken()]);
            fireEvent.click(tick());
            act(() => {
                const { options } = web.sent[0];
                (options[failure] as (why: unknown) => unknown)({});
                options.onFinish?.({} as never);
            });
            expect(tick().getAttribute('aria-checked')).toBe('false');
            expect(screen.getByRole('alert').textContent).toBe(
                'This was not saved. Try again.',
            );

            fireEvent.click(tick());
            expect(web.sent).toHaveLength(2);
            expect(screen.queryByRole('alert')).toBeNull();
        }
    });

    it('f026 AS3-8 leaves the row where it is, and asks only for the totals', () => {
        show(
            [taken(), taken({ id: 'p2', name: 'Soap' })],
            filtered({ show: 'open' }),
        );
        fireEvent.click(tick());
        expect(web.sent[0].options).toMatchObject({
            only: ['totals', 'paymentsToCheck'],
            preserveScroll: true,
        });
        expect(screen.getAllByRole('checkbox')).toHaveLength(2);
    });
});

it('f026 AS3-8 a late answer leaves the filter picked meanwhile', () => {
    show([taken()]);
    fireEvent.click(tick());
    const { options } = web.sent[0];
    const answer = { url: '/shops/s1/payments/taken' } as Parameters<
        NonNullable<typeof options.onBeforeUpdate>
    >[0];
    history.pushState({}, '', '/shops/s1/payments/taken?show=look');
    options.onBeforeUpdate?.(answer);
    void options.onSuccess?.(answer);
    history.pushState({}, '', '/');

    expect(answer.url).toBe('/shops/s1/payments/taken?show=look');
    expect(web.sent.at(-1)).toMatchObject({
        url: 'reload',
        options: { only: ['totals', 'paymentsToCheck'] },
    });
});

describe('finding a number', () => {
    it('f026 AS4-3 needs four characters, then looks in all days', () => {
        vi.useFakeTimers();
        const { rerender } = show([taken()], filtered({ from: '2026-12-01' }));
        type('20 4');
        act(() => vi.runAllTimers());
        expect(screen.getByText('Type at least 4 characters.')).toBeTruthy();
        expect(screen.queryByRole('table')).toBeNull();
        expect(web.sent).toHaveLength(0);

        type('20 46');
        act(() => vi.runAllTimers());
        expect(web.sent.at(-1)?.url).toBe(
            '/shops/s1/payments/taken?from=2026-12-01&number=20+46',
        );

        rerender(
            page([taken()], filtered({ from: '2026-12-01', number: '20 46' })),
        );
        expect(
            screen.getByText('Searched in all days and methods.'),
        ).toBeTruthy();
        expect(
            screen.getByText('No other payment has this number.'),
        ).toBeTruthy();
    });

    it('f026 AS4-4 says when no payment has it', () => {
        show([], filtered({ number: '99999' }));
        expect(
            screen.getByText(
                'No payment has this number. One without a reference, or still on a device, cannot be found.',
            ),
        ).toBeTruthy();
    });

    it('f026 AS4-5 brings back the days, the method and the choice when it is cleared', () => {
        vi.useFakeTimers();
        show(
            [taken()],
            filtered({
                from: '2026-12-01',
                method: 'm-gcash',
                show: 'open',
                number: '204615',
            }),
        );
        type('');
        act(() => vi.runAllTimers());
        expect(web.sent.at(-1)?.url).toBe(
            '/shops/s1/payments/taken?from=2026-12-01&method=m-gcash&show=open',
        );
    });
});

describe('what was read from the receipt', () => {
    const receipt = {
        amount: peso(14_000),
        day: '2026-12-26',
        time: null,
        reference: '1F70 0A3C 5521',
        instapay: null,
        account: null,
        account_name: null,
    };

    it('f026 AS5-1 is said, without what was not on it', () => {
        show([taken({ receipt })]);
        open();
        expect(sheet().getByText('Read from the receipt')).toBeTruthy();
        expect(fact('Date and time')).toBe('Dec 26, 2026');
        expect(fact('InstaPay number')).toBe('Not on the receipt');
        expect(fact('Paid to')).toBeUndefined();
    });

    it('f026 AS5-8 stays when the photo is erased', () => {
        show([taken({ receipt, photo: 'erased' })]);
        open();
        expect(
            sheet().getByText('The photo was erased after 90 days.'),
        ).toBeTruthy();
        expect(fact('Main reference')).toBe('1F70 0A3C 5521');
    });
});

describe('what does not fit', () => {
    it.each([
        [
            'f026 AS6-1',
            'Receipt says ₱400.00',
            'The receipt says ₱400.00. The payment is ₱140.00.',
        ],
        [
            'f026 AS6-2',
            'Receipt from Dec 20',
            'The receipt is from Dec 20, 8:15 AM. The payment was made Dec 27, 10:32 AM.',
        ],
        [
            'f026 AS6-3',
            'Paid to another account',
            'The receipt says 0999 555 0100. The customer was shown 0917 555 0142.',
        ],
        [
            'f026 AS6-4',
            'Still processing',
            'The receipt says that the payment is still processing.',
        ],
    ])('%s is on the row, and with both values when open', (_, short, text) => {
        show([taken({ doubts: [{ short, text }] })]);
        const note = row('Order 17, Nilo').getByText(short);
        expect(note.dataset.note).toBe('warns');
        open();
        expect(sheet().getByText(text)).toBeTruthy();
    });

    it('f026 AS6-5 names the other payment on each of the two', () => {
        const same = (id: string, name: string) => ({
            short: 'Same InstaPay number',
            text: `${name} has the same InstaPay number, 204615.`,
            id,
            name,
        });
        show([
            taken({ doubts: [same('p2', 'Soap')] }),
            taken({
                id: 'p2',
                name: 'Soap',
                doubts: [same('p1', 'Order 17, Nilo')],
            }),
        ]);
        open();
        expect(sheet().getByText(/^Soap has the same/)).toBeTruthy();
        fireEvent.click(sheet().getByRole('button', { name: 'Next' }));
        expect(sheet().getByText(/^Order 17, Nilo has the same/)).toBeTruthy();
    });

    it('f026 AS6-8 still says it once received, and asks for the count again', () => {
        const doubts = [
            { short: 'Receipt says ₱400.00', text: 'Both.' },
            { short: 'Receipt from Dec 20', text: 'Both days.' },
        ];
        show([taken({ doubts })]);
        const note = () =>
            row('Order 17, Nilo').getByText('Receipt says ₱400.00, and 1 more');
        expect(note().dataset.note).toBe('warns');
        fireEvent.click(tick());
        expect(note().dataset.note).toBe('says');
        expect(web.sent[0].options.only).toContain('paymentsToCheck');
    });
});
