import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import PaymentChoice from '@/components/PaymentChoice';
import type { CounterMethod } from '@/types';

// 015 AS2-9: the Counter offers the methods and shows the code of the one chosen, as the app does.

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        props: {
            currentShop: { id: 'shop-1', name: 'Main', currency: 'PHP' },
        },
    }),
}));

afterEach(cleanup);

const bpi: CounterMethod = {
    id: 'm-bpi',
    version_id: 'v-bpi',
    name: 'BPI',
    asks_reference: true,
    number: null,
    code: {
        kind: 'personal',
        account_name: 'JUAN D.',
        full_name: 'Juan Dela Cruz',
        takes_amount: true,
    },
};
const maya: CounterMethod = {
    ...bpi,
    id: 'm-maya',
    version_id: 'v-maya',
    name: 'Maya',
    code: {
        kind: 'business',
        account_name: 'ANA C.',
        full_name: null,
        takes_amount: false,
    },
};
const card: CounterMethod = {
    id: 'm-card',
    version_id: 'v-card',
    name: 'Card',
    asks_reference: false,
    number: '0917-555 0123',
    code: null,
};

function Choice({
    methods,
    totalMinor,
}: {
    methods: CounterMethod[];
    totalMinor: number;
}) {
    const [payBy, setPayBy] = useState('cash');
    const [reference, setReference] = useState('');

    return (
        <PaymentChoice
            methods={methods}
            payBy={payBy}
            onPayBy={setPayBy}
            reference={reference}
            onReference={setReference}
            totalMinor={totalMinor}
            errors={{}}
        />
    );
}

const show = (totalMinor = 14000, methods = [bpi, card, maya]) =>
    render(<Choice methods={methods} totalMinor={totalMinor} />);
const payBy = (name: string) =>
    act(() => {
        fireEvent.click(screen.getByRole('radio', { name }));
    });
const shown = () => within(screen.getByRole('region', { name: /^Pay with/ }));
const source = () => screen.getByRole('img').getAttribute('src');

describe('PaymentChoice', () => {
    it('f015 AS2-9 shows nothing to choose with only cash', () => {
        const { container } = show(14000, []);
        expect(container.textContent).toBe('');
    });

    it('f015 AS2-9 shows whom to pay and how much, with the code', () => {
        show();
        expect(screen.queryByRole('img')).toBeNull();
        payBy('BPI');

        for (const text of [
            'Main',
            'BPI',
            'JUAN D.',
            'Juan Dela Cruz',
            '₱140.00',
        ]) {
            expect(shown().getByText(text)).toBeTruthy();
        }

        expect(
            screen.getByRole('img', { name: 'Code for ₱140.00, BPI, JUAN D.' }),
        ).toBeTruthy();
        expect(source()).toBe(
            '/methods/m-bpi/code?amount_minor=14000&version=v-bpi',
        );
    });

    it('f015 AS2-9 names the kind of code to scan', () => {
        show();
        payBy('BPI');
        expect(screen.getByText('InstaPay QR')).toBeTruthy();
        payBy('Maya');
        expect(screen.getByText('QR Ph')).toBeTruthy();
        payBy('Card');
        expect(screen.queryByText(/InstaPay QR|QR Ph/)).toBeNull();
    });

    it('f015 AS2-9 never leaves the code of an earlier total', () => {
        const { rerender } = show();
        payBy('BPI');
        const before = screen.getByRole('img');
        rerender(<Choice methods={[bpi, card, maya]} totalMinor={20000} />);
        expect(source()).toContain('amount_minor=20000');
        // Another element: an old picture would stay until the new one is there.
        expect(screen.getByRole('img')).not.toBe(before);
        rerender(<Choice methods={[bpi, card, maya]} totalMinor={0} />);
        expect(screen.queryByRole('img')).toBeNull();
    });

    it('f015 AS2-9 shows the plain code when an app does not take it', () => {
        show();
        payBy('BPI');
        fireEvent.click(
            screen.getByRole('button', { name: 'Code not accepted' }),
        );
        expect(source()).toBe('/methods/m-bpi/code?version=v-bpi');
        expect(screen.getByText('The customer types ₱140.00.')).toBeTruthy();
        expect(
            screen.queryByRole('button', { name: 'Code not accepted' }),
        ).toBeNull();
        payBy('Maya');
        payBy('BPI');
        expect(source()).toContain('amount_minor=14000');
    });

    it('f015 AS2-9 has the customer type the amount when the code has none', () => {
        show();
        payBy('Maya');
        expect(source()).toBe('/methods/m-maya/code?version=v-maya');
        expect(screen.getByText('The customer types ₱140.00.')).toBeTruthy();
    });

    it('f015 AS6-6 shows the number and the amount, both large, without a code', () => {
        show();
        payBy('Card');
        const text = (said: string) =>
            shown().getByText((_, el) => el?.textContent === said, {
                selector: 'p',
            });
        expect(text('Main')).toBeTruthy();
        expect(text('Card')).toBeTruthy();
        const size = (el: HTMLElement) =>
            [...el.classList].filter((c) => /^text-\d?xl$/.test(c));
        expect(size(text('0917-555 0123'))).toEqual(['text-3xl']);
        expect(size(text('₱140.00'))).toEqual(['text-3xl']);
        expect(
            screen.queryByRole('button', { name: 'Code not accepted' }),
        ).toBeNull();
        expect(screen.queryByText(/The customer types/)).toBeNull();
        expect(screen.queryByRole('img')).toBeNull();
        expect(screen.queryByLabelText(/reference number/)).toBeNull();
    });

    it('f026 AS6-7 takes a number as it stands on the receipt', () => {
        show();
        payBy('BPI');
        const field = screen.getByLabelText<HTMLInputElement>(/reference/i);
        fireEvent.change(field, { target: { value: '7AD1 40EC-B92F' } });
        expect(field.value).toBe('7AD1 40EC-B92F');
        expect(field.checkValidity()).toBe(true);
    });

    it('f015 AS2-9 says when a code cannot be shown', () => {
        show();
        payBy('BPI');
        fireEvent.error(screen.getByRole('img'));
        expect(screen.queryByRole('img')).toBeNull();
        expect(screen.getByRole('alert').textContent).toBe(
            'This code cannot be shown. Use another payment method.',
        );
    });
});
