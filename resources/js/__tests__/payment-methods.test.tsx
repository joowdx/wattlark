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

// 015 US6: the shop's payment methods, cash first, and adding one without a code.

const state = vi.hoisted(() => ({
    errors: {} as Record<string, string>,
    patched: [] as { url: string; body: unknown }[],
}));

vi.mock('@/components/SetupNav', () => ({ default: () => null }));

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
    },
    usePage: () => ({ props: { currentShop: { id: 'shop-1' } }, flash: {} }),
}));

beforeEach(() => {
    state.errors = {};
    state.patched = [];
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
    code: null,
    ...more,
});

const rows = () => screen.getAllByRole('listitem');
const row = (name: string) =>
    screen.getByRole('heading', { name }).closest('li')!;
const sent = (form: HTMLFormElement) =>
    Object.fromEntries(new FormData(form).entries());

describe('payment methods', () => {
    it('f015 AS5-6 lists cash first, with nothing to change on it', () => {
        render(<PaymentMethods methods={[method('BPI'), method('GCash')]} />);
        const names = screen
            .getAllByRole('heading', { level: 2 })
            .map((h) => h.textContent);
        expect(names).toEqual(['Cash', 'BPI', 'GCash']);
        expect(within(rows()[0]).queryAllByRole('button')).toEqual([]);
        expect(within(rows()[1]).queryAllByRole('button')).not.toEqual([]);
    });

    it('f015 AS6-1 adds a method by its name alone', () => {
        render(<PaymentMethods methods={[]} />);
        fireEvent.click(screen.getByRole('button', { name: 'Without a code' }));
        fireEvent.change(screen.getByLabelText('Name'), {
            target: { value: 'Card' },
        });
        const form = screen.getByLabelText('Name').closest('form')!;
        expect(form.dataset.to).toBe('post /shops/shop-1/payment-methods');
        expect(sent(form)).toEqual({ name: 'Card', asks_reference: '1' });
    });

    it('f015 AS6-3 shows why a name is refused', () => {
        state.errors = { name: 'GCash is already in the list.' };
        render(<PaymentMethods methods={[method('GCash')]} />);
        fireEvent.click(screen.getByRole('button', { name: 'Without a code' }));
        expect(screen.getByText('GCash is already in the list.')).toBeTruthy();
    });

    it('f015 AS6-2 changes the name and whether a reference is asked', () => {
        render(
            <PaymentMethods
                methods={[method('GCash', { asks_reference: false })]}
            />,
        );
        expect(row('GCash').textContent).toContain('No reference number');
        fireEvent.click(
            within(row('GCash')).getByRole('button', { name: 'Edit' }),
        );
        const form = screen.getByLabelText('Name').closest('form')!;
        expect(form.dataset.to).toBe('patch /payment-methods/gcash');
        expect(sent(form)).toEqual({ name: 'GCash', asks_reference: '0' });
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
});
