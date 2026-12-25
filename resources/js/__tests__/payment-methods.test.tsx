import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import PaymentMethods from '@/pages/PaymentMethods/Index';
import type { PaymentMethodRow } from '@/types';

// 015 US6: the shop's payment methods, cash first, and adding one by its name and number.

const state = vi.hoisted(() => ({
    errors: {} as Record<string, string>,
    patched: [] as { url: string; body: unknown }[],
    deleted: [] as string[],
    refusal: null as string | null,
}));

vi.mock('@/components/SetupHeader', () => ({ default: () => null }));

vi.mock('@inertiajs/react', () => ({
    Form: ({
        action,
        method,
        children,
    }: {
        action: string;
        method: string;
        children: (form: unknown) => ReactNode;
    }) => (
        <form data-to={`${method} ${action}`}>
            {children({ errors: state.errors, processing: false })}
        </form>
    ),
    router: {
        patch: (url: string, body: unknown) =>
            state.patched.push({ url, body }),
        delete: (
            url: string,
            on: {
                onError: (errors: Record<string, string>) => void;
                onFinish: () => void;
            },
        ) => {
            state.deleted.push(url);

            if (state.refusal) {
                on.onError({ payment_method: state.refusal });
            }

            on.onFinish();
        },
    },
    usePage: () => ({ props: { currentShop: { id: 'shop-1' } }, flash: {} }),
}));

beforeEach(() => {
    state.errors = {};
    state.patched = [];
    state.deleted = [];
    state.refusal = null;
});
afterEach(cleanup);

const method = (
    name: string,
    more: Partial<PaymentMethodRow> = {},
): PaymentMethodRow => ({
    id: name.toLowerCase(),
    name,
    active: true,
    asks_reference: true,
    number: '0917 555 0123',
    can_delete: false,
    code: null,
    ...more,
});

const UNCHECKED =
    'This number is not checked with any bank. Compare it with your account.';

const rows = () => screen.getAllByRole('listitem');
const row = (name: string) =>
    screen.getByText(name, { selector: 'li *' }).closest('li')!;
const sent = (form: HTMLFormElement) =>
    Object.fromEntries(new FormData(form).entries());

describe('payment methods', () => {
    it('f015 AS5-6 lists cash first, with nothing to change on it', () => {
        render(<PaymentMethods methods={[method('BPI'), method('GCash')]} />);
        expect(rows()).toEqual([row('Cash'), row('BPI'), row('GCash')]);
        expect(within(rows()[0]).queryAllByRole('button')).toEqual([]);
        expect(within(rows()[1]).queryAllByRole('button')).not.toEqual([]);
    });

    it('f015 AS6-1 adds a method by its name and number', () => {
        render(<PaymentMethods methods={[]} />);
        fireEvent.click(
            screen.getByRole('button', { name: 'Name and number' }),
        );
        fireEvent.change(screen.getByLabelText('Name'), {
            target: { value: 'Maya' },
        });
        const number = screen.getByLabelText<HTMLInputElement>('Number');
        expect(number.required).toBe(true);
        expect(number.maxLength).toBe(60);
        fireEvent.change(number, { target: { value: '0917 555 0199' } });
        expect(screen.getByText(UNCHECKED)).toBeTruthy();
        const form = screen.getByLabelText('Name').closest('form')!;
        expect(form.dataset.to).toBe('post /shops/shop-1/payment-methods');
        expect(sent(form)).toEqual({
            name: 'Maya',
            number: '0917 555 0199',
            asks_reference: '1',
        });
    });

    it('f015 AS6-5 says which field is wrong and keeps what was typed', () => {
        const { rerender } = render(<PaymentMethods methods={[]} />);
        fireEvent.click(
            screen.getByRole('button', { name: 'Name and number' }),
        );
        fireEvent.change(screen.getByLabelText('Number'), {
            target: { value: '12' },
        });
        state.errors = { name: 'Enter a name.', number: 'Use 4 to 30 digits.' };
        rerender(<PaymentMethods methods={[]} />);

        const says = (label: string) =>
            screen
                .getByLabelText(label)
                .getAttribute('aria-describedby')!
                .split(' ')
                .map((id) => document.getElementById(id)?.textContent);
        expect(says('Name')).toContain('Enter a name.');
        expect(says('Number')).toContain('Use 4 to 30 digits.');
        expect(screen.getByLabelText<HTMLInputElement>('Number').value).toBe(
            '12',
        );
    });

    it('f015 AS6-3 shows why a name is refused', () => {
        state.errors = { name: 'GCash is already in the list.' };
        render(<PaymentMethods methods={[method('GCash')]} />);
        fireEvent.click(
            screen.getByRole('button', { name: 'Name and number' }),
        );
        expect(screen.getByText('GCash is already in the list.')).toBeTruthy();
    });

    it('f015 AS6-7 changes the name, the number and whether a reference is asked', () => {
        render(
            <PaymentMethods
                methods={[method('GCash', { asks_reference: false })]}
            />,
        );
        expect(within(row('GCash')).getByText('0917 555 0123')).toBeTruthy();
        expect(row('GCash').textContent).toContain('No reference number');
        fireEvent.click(
            within(row('GCash')).getByRole('button', { name: 'Edit' }),
        );
        const form = screen.getByLabelText('Name').closest('form')!;
        expect(form.dataset.to).toBe('patch /payment-methods/gcash');
        expect(sent(form)).toEqual({
            name: 'GCash',
            number: '0917 555 0123',
            asks_reference: '0',
        });
        expect(screen.getByText(UNCHECKED)).toBeTruthy();
    });

    it('f015 marks a method that is off and turns it on again', () => {
        render(<PaymentMethods methods={[method('BPI', { active: false })]} />);
        expect(within(row('BPI')).getByText('Off')).toBeTruthy();
        fireEvent.click(
            within(row('BPI')).getByRole('button', { name: 'Turn on' }),
        );
        expect(state.patched).toEqual([
            { url: '/payment-methods/bpi', body: { active: '1' } },
        ]);
    });

    it('f015 asks before it turns a method off', () => {
        render(<PaymentMethods methods={[method('BPI')]} />);
        fireEvent.click(
            within(row('BPI')).getByRole('button', { name: 'Turn off' }),
        );
        expect(state.patched).toEqual([]);
        fireEvent.click(
            within(screen.getByRole('alertdialog')).getByRole('button', {
                name: 'Turn off',
            }),
        );
        expect(state.patched).toEqual([
            { url: '/payment-methods/bpi', body: { active: '0' } },
        ]);
    });

    const askToDelete = (name: string) => {
        fireEvent.click(
            within(row(name)).getByRole('button', { name: 'Delete' }),
        );

        return within(screen.getByRole('alertdialog'));
    };

    it('f015 AS9-2 deletes only after the question is confirmed', () => {
        render(
            <PaymentMethods methods={[method('Card', { can_delete: true })]} />,
        );
        const question = askToDelete('Card');
        expect(question.getByText('Delete Card?')).toBeTruthy();
        expect(
            question.getByText('It was never used. This cannot be undone.'),
        ).toBeTruthy();
        fireEvent.click(question.getByRole('button', { name: 'Cancel' }));
        expect(state.deleted).toEqual([]);

        fireEvent.click(
            askToDelete('Card').getByRole('button', { name: 'Delete' }),
        );
        expect(state.deleted).toEqual(['/payment-methods/card']);
    });

    it('f015 AS9-3 offers no deleting of a method that was used', () => {
        render(
            <PaymentMethods
                methods={[
                    method('GCash'),
                    method('BPI', { active: false, can_delete: true }),
                ]}
            />,
        );
        const buttons = (name: string) =>
            within(row(name))
                .getAllByRole('button')
                .map((button) => button.textContent);
        expect(buttons('GCash')).toEqual(['Edit', 'Add a code', 'Turn off']);
        expect(buttons('BPI')).toContain('Delete');
    });

    it('f015 AS9-5 says why a method that was just used is kept', () => {
        state.refusal =
            'Card has been used, so it cannot be deleted. Turn it off instead.';
        const { rerender } = render(
            <PaymentMethods methods={[method('Card', { can_delete: true })]} />,
        );
        fireEvent.click(
            askToDelete('Card').getByRole('button', { name: 'Delete' }),
        );
        rerender(<PaymentMethods methods={[method('Card')]} />);
        expect(within(row('Card')).getByRole('alert').textContent).toBe(
            state.refusal,
        );
        expect(
            within(row('Card')).queryByRole('button', { name: 'Delete' }),
        ).toBeNull();
        fireEvent.click(
            within(row('Card')).getByRole('button', { name: 'Turn off' }),
        );
        fireEvent.click(
            within(screen.getByRole('alertdialog')).getByRole('button', {
                name: 'Turn off',
            }),
        );
        expect(within(row('Card')).queryByRole('alert')).toBeNull();
    });
});
