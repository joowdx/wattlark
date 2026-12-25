import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { FormEvent, ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import PaymentMethods from '@/pages/PaymentMethods/Index';
import type { CodeReading, MethodCode, PaymentMethodRow } from '@/types';

// 015 US1, US3 and US5: a method's payment code, read from a picture, tried and replaced.

type Sent = { to: string; body: Record<string, unknown> };
type Answer = { flash: Record<string, unknown> };

const state = vi.hoisted(() => ({
    errors: {} as Record<string, string>,
    sent: [] as Sent[],
    succeed: null as ((page: Answer) => void) | null,
}));

vi.mock('@/components/SetupHeader', () => ({ default: () => null }));

vi.mock('@inertiajs/react', () => {
    const keep = (sent: Sent, onSuccess?: (page: Answer) => void) => {
        state.sent.push(sent);
        state.succeed = onSuccess ?? null;
    };

    return {
        Form: ({
            action,
            method,
            onSuccess,
            children,
        }: {
            action: string;
            method: string;
            onSuccess?: (page: Answer) => void;
            children: (form: unknown) => ReactNode;
        }) => (
            <form
                // jsdom counts a file given by a test as missing.
                noValidate
                onSubmit={(e: FormEvent<HTMLFormElement>) => {
                    e.preventDefault();
                    const body = new FormData(e.currentTarget);
                    keep(
                        {
                            to: `${method} ${action}`,
                            body: Object.fromEntries(body.entries()),
                        },
                        onSuccess,
                    );
                }}
            >
                {children({ errors: state.errors, processing: false })}
            </form>
        ),
        router: {
            post: (
                url: string,
                body: Record<string, unknown>,
                options: { onSuccess?: (page: Answer) => void },
            ) => keep({ to: `post ${url}`, body }, options.onSuccess),
        },
        usePage: () => ({
            props: {
                currentShop: { id: 'shop-1', time_zone: 'Asia/Manila' },
                errors: state.errors,
            },
            flash: {},
        }),
    };
});

beforeEach(() => {
    state.errors = {};
    state.sent = [];
    state.succeed = null;
});
afterEach(cleanup);

const code = (more: Partial<MethodCode> = {}): MethodCode => ({
    id: 'code-1',
    kind: 'personal',
    bank: { id: 'BOPIPHMMXXX', name: 'BPI' },
    account_name: 'JUAN D.',
    account_end: '4821',
    full_name: null,
    takes_amount: null,
    tried_ms: null,
    ...more,
});

const method = (
    name: string,
    more: Partial<PaymentMethodRow> = {},
): PaymentMethodRow => ({
    id: name.toLowerCase(),
    name,
    active: true,
    asks_reference: true,
    number: more.code ? null : '0917 555 0123',
    can_delete: false,
    code: null,
    ...more,
});

const reading = (more: Partial<CodeReading> = {}): CodeReading => ({
    content: '000201…',
    kind: 'personal',
    bank: { id: 'BOPIPHMMXXX', name: 'BPI' },
    account_name: 'JUAN D.',
    account_end: '4821',
    other_account: false,
    ...more,
});

const row = (name: string) =>
    within(screen.getByText(name, { selector: 'li *' }).closest('li')!);
const press = (name: string) =>
    fireEvent.click(screen.getByRole('button', { name }));
const answer = (flash: Record<string, unknown>) =>
    act(() => state.succeed!({ flash }));
const field = (label: string) =>
    screen.getByLabelText(label) as HTMLInputElement;

/** Gives a picture, of which the server reads `read`. */
function read(read: CodeReading) {
    fireEvent.change(field('Picture of the QR code'), {
        target: { files: [new File(['picture'], 'code.png')] },
    });
    press('Read the code');
    answer({ reading: read });
}

function addFrom(found: CodeReading) {
    render(<PaymentMethods methods={[]} />);
    press('From a QR code');
    read(found);
}

describe('a method from its code', () => {
    it('f015 AS1-1 shows what the code says and adds nothing yet', () => {
        addFrom(reading());
        expect(state.sent.map((s) => s.to)).toEqual([
            'post /shops/shop-1/payment-code-readings',
        ]);
        expect(state.sent[0].body.picture).toBeInstanceOf(File);

        for (const text of ['BPI', 'JUAN D.', '4821', 'Personal']) {
            expect(screen.getByText(text)).toBeTruthy();
        }

        expect(
            screen.getByText(
                'These checks do not prove that the account is yours. Check the details.',
            ),
        ).toBeTruthy();
    });

    it('f015 AS1-1 adds it when the owner confirms', () => {
        addFrom(reading());
        expect(field('Name').value).toBe('BPI');
        fireEvent.change(field('Name'), { target: { value: 'BPI Laundry' } });
        press('Add');
        expect(state.sent[1]).toEqual({
            to: 'post /shops/shop-1/payment-methods',
            body: {
                content: '000201…',
                name: 'BPI Laundry',
                asks_reference: '1',
                full_name: '',
            },
        });
    });

    it('f015 AS1-2 asks for a name when the bank is not known', () => {
        addFrom(reading({ bank: { id: 'XXXXPHMMXXX', name: null } }));
        expect(screen.getByText('Bank code XXXXPHMMXXX')).toBeTruthy();
        expect(field('Name').value).toBe('');
        expect(field('Name').required).toBe(true);
    });

    it('f015 AS1-9 says that a shop may need a business code', () => {
        const note = /Banks keep personal and business accounts apart/;
        addFrom(reading());
        expect(screen.getByText(note)).toBeTruthy();
        cleanup();
        addFrom(reading({ kind: 'business' }));
        expect(screen.getByText('Business')).toBeTruthy();
        expect(screen.queryByText(note)).toBeNull();
    });

    it('f015 needs the full name when the code has no name', () => {
        addFrom(reading());
        expect(field('Full name').required).toBe(false);
        cleanup();
        addFrom(reading({ account_name: null }));
        expect(field('Full name').required).toBe(true);
    });

    it('f015 AS1-4 shows why a picture is refused, beside it', () => {
        state.errors = {
            picture: 'No QR code could be read from this picture.',
            _code: 'unreadable',
        };
        render(<PaymentMethods methods={[]} />);
        press('From a QR code');
        const said = 'No QR code could be read from this picture.';
        expect(screen.getByText(said).id).toBe(
            field('Picture of the QR code')
                .getAttribute('aria-describedby')!
                .split(' ')[0],
        );
    });

    it('f015 AS1-8 shows why the details are refused', () => {
        state.errors = { content: 'This account is already used by GCash.' };
        addFrom(reading());
        expect(
            screen.getByText('This account is already used by GCash.'),
        ).toBeTruthy();
    });

    it('f015 AS1-10 says in the list which account a method pays into', () => {
        const business = code({
            kind: 'business',
            bank: { id: 'XXXXPHMMXXX', name: null },
            account_name: null,
            full_name: 'Juan Dela Cruz',
        });
        render(
            <PaymentMethods
                methods={[
                    method('BPI', { code: code() }),
                    method('Maya', { code: business }),
                    method('Card'),
                ]}
            />,
        );
        expect(
            row('BPI').getByText('Personal · BPI · JUAN D. · ends in 4821'),
        ).toBeTruthy();
        expect(
            row('Maya').getByText(
                'Business · Bank code XXXXPHMMXXX · Juan Dela Cruz · ends in 4821',
            ),
        ).toBeTruthy();
        expect(row('Card').getByText('0917 555 0123')).toBeTruthy();
    });
});

describe('trying a code', () => {
    const question =
        /Scan this with an app of another account. Does it show ₱1.00 and your name\? You do not need to pay\./;
    const open = () => {
        render(<PaymentMethods methods={[method('BPI', { code: code() })]} />);
        press('Try the code');
    };

    it('f015 AS3-1 opens after a method got its code', () => {
        const { rerender } = render(<PaymentMethods methods={[]} />);
        press('From a QR code');
        read(reading());
        press('Add');
        rerender(
            <PaymentMethods methods={[method('BPI', { code: code() })]} />,
        );
        answer({ try_code: 'bpi' });
        const dialog = within(screen.getByRole('dialog'));
        expect(dialog.getByText(question)).toBeTruthy();
        expect(dialog.getByText('InstaPay QR')).toBeTruthy();
        expect(
            dialog
                .getByRole('img', { name: 'Code for ₱1.00, BPI' })
                .getAttribute('src'),
        ).toBe('/payment-methods/bpi/code-trial?code_id=code-1');
    });

    it('f015 AS3-1 says that a code was not tried', () => {
        render(<PaymentMethods methods={[method('BPI', { code: code() })]} />);
        expect(row('BPI').getByText(/Not tried yet/)).toBeTruthy();
    });

    it.each([
        ['AS3-2', 'Yes, it shows ₱1.00', '1'],
        ['AS3-3', 'No', '0'],
    ])('f015 %s sends the answer “%s”', (_, button, worked) => {
        open();
        press(button);
        expect(state.sent).toEqual([
            {
                to: 'post /payment-methods/bpi/code-trial',
                body: { code_id: 'code-1', worked },
            },
        ]);
        answer({});
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('f015 closes without an answer', () => {
        open();
        press('Later');
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(state.sent).toEqual([]);
    });

    it('f015 AS3-3 keeps the last answer in the list, with its date', () => {
        const tried_ms = Date.UTC(2026, 11, 24, 4);
        render(
            <PaymentMethods
                methods={[
                    method('BPI', {
                        code: code({ takes_amount: true, tried_ms }),
                    }),
                    method('Maya', {
                        code: code({ takes_amount: false, tried_ms }),
                    }),
                ]}
            />,
        );
        expect(
            row('BPI').getByText(/Amount is in the code · Tried Dec 24/),
        ).toBeTruthy();
        expect(
            row('Maya').getByText(
                /Amount is typed by the customer · Tried Dec 24/,
            ),
        ).toBeTruthy();
    });
});

describe('another code', () => {
    const newCode = (found: CodeReading) => {
        const old = code({ full_name: 'Juan Dela Cruz' });
        render(<PaymentMethods methods={[method('BPI', { code: old })]} />);
        press('New code');
        read(found);
    };

    it('f015 AS5-3 shows both accounts before it changes', () => {
        newCode(
            reading({
                account_name: 'ANA C.',
                account_end: '9900',
                other_account: true,
            }),
        );
        expect(state.sent[0].body.method_id).toBe('bpi');
        const side = (name: string) =>
            within(screen.getByRole('group', { name }));
        expect(side('Account now').getByText('JUAN D.')).toBeTruthy();
        expect(side('New account').getByText('ANA C.')).toBeTruthy();
        expect(field('Full name').value).toBe('');
        press('Change the account');
        expect(state.sent[1]).toEqual({
            to: 'put /payment-methods/bpi/code',
            body: { content: '000201…', full_name: '', other_account: '1' },
        });
    });

    it('f015 takes a new code of the same account without a warning', () => {
        newCode(reading());
        expect(screen.queryByRole('group', { name: 'Account now' })).toBeNull();
        press('Use this code');
        expect(state.sent[1].body).toEqual({
            content: '000201…',
            full_name: 'Juan Dela Cruz',
        });
    });

    it('f015 AS6-4 gives a method its first code', () => {
        render(<PaymentMethods methods={[method('Card')]} />);
        expect(row('Card').queryByRole('button', { name: 'New code' })).toBe(
            null,
        );
        press('Add a code');
        read(reading());
        press('Use this code');
        expect(state.sent[1].to).toBe('put /payment-methods/card/code');
    });

    it('f015 changes the full name only of a method with a code', () => {
        render(
            <PaymentMethods
                methods={[method('BPI', { code: code() }), method('Card')]}
            />,
        );
        fireEvent.click(row('Card').getByRole('button', { name: 'Edit' }));
        expect(screen.queryByLabelText('Full name')).toBeNull();
        press('Cancel');
        fireEvent.click(row('BPI').getByRole('button', { name: 'Edit' }));
        expect(screen.queryByLabelText('Number')).toBeNull();
        expect(field('Full name').value).toBe('');
    });
});
