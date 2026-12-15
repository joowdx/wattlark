import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import {
    afterEach,
    beforeAll,
    beforeEach,
    describe,
    expect,
    it,
    vi,
} from 'vitest';
import SaleForm from '@/components/SaleForm';

// The sale form (003 T053): the machine select follows the item's kind, a server error shows on
// its line, and the button cannot be pressed twice while a sale is on its way.

const state = vi.hoisted(() => ({
    errors: {} as Record<string, string>,
    processing: false,
    posted: [] as { url: string; body: Record<string, unknown> }[],
}));

vi.mock('@inertiajs/react', async () => {
    const React = await import('react');

    return {
        usePage: () => ({ props: {}, flash: {} }),
        useForm: <T extends Record<string, unknown>>(initial: T) => {
            const [data, setAll] = React.useState(initial);
            const transform = React.useRef(
                (d: T) => d as Record<string, unknown>,
            );

            return {
                data,
                errors: state.errors,
                processing: state.processing,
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

beforeAll(() => {
    // Radix Select asks for these, which jsdom lacks.
    Element.prototype.hasPointerCapture ??= () => false;
    Element.prototype.releasePointerCapture ??= () => {};
    Element.prototype.scrollIntoView ??= () => {};
});

beforeEach(() => {
    state.errors = {};
    state.processing = false;
    state.posted = [];
});
afterEach(cleanup);

const money = (minor: number) => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});
const items = [
    { id: 'wash', name: 'Wash', kind: 'washer' as const, price: money(6000) },
    { id: 'dry', name: 'Dry', kind: 'dryer' as const, price: money(5000) },
    {
        id: 'soap',
        name: 'Detergent',
        kind: 'service' as const,
        price: money(1500),
    },
];
const machines = [
    { id: 'w1', name: 'Washer 1', kind: 'washer' as const },
    { id: 'w2', name: 'Washer 2', kind: 'washer' as const },
    { id: 'd1', name: 'Dryer 1', kind: 'dryer' as const },
];

function sale() {
    return render(
        <SaleForm
            shiftId="s1"
            items={items}
            machines={machines}
            submitKey="k1"
        />,
    );
}

function pick(label: string | RegExp, option: string) {
    fireEvent.keyDown(screen.getByLabelText(label), { key: 'Enter' });
    fireEvent.click(screen.getByRole('option', { name: option }));
}

function optionsOf(label: string | RegExp): string[] {
    fireEvent.keyDown(screen.getByLabelText(label), { key: 'Enter' });
    const names = screen.getAllByRole('option').map((o) => o.textContent ?? '');
    fireEvent.keyDown(screen.getByRole('listbox'), { key: 'Escape' });

    return names;
}

describe('SaleForm', () => {
    it('offers only the machines of the item’s kind, and none for goods', () => {
        sale();
        expect(optionsOf(/which washer/i)).toEqual([
            'Pick the washer',
            'Washer 1',
            'Washer 2',
        ]);

        pick('Item', 'Dry (₱50.00)');
        expect(screen.queryByLabelText(/which washer/i)).toBeNull();
        // The only dryer is picked for the attendant.
        expect(screen.getByLabelText(/which dryer/i).textContent).toContain(
            'Dryer 1',
        );

        pick('Item', 'Detergent (₱15.00)');
        expect(screen.queryByLabelText(/which/i)).toBeNull();
    });

    it('sends the shown price and the machine, and no machine for goods', () => {
        sale();
        pick(/which washer/i, 'Washer 2');
        fireEvent.click(
            screen.getByRole('button', { name: /add another item/i }),
        );
        const second = screen.getAllByLabelText('Item')[1];
        fireEvent.keyDown(second, { key: 'Enter' });
        fireEvent.click(
            screen.getByRole('option', { name: 'Detergent (₱15.00)' }),
        );
        fireEvent.click(screen.getByRole('button', { name: 'Record sale' }));

        expect(state.posted).toEqual([
            {
                url: '/shifts/s1/sales',
                body: {
                    submit_key: 'k1',
                    payment: 'cash',
                    gcash_ref: null,
                    lines: [
                        {
                            item_id: 'wash',
                            machine_id: 'w2',
                            quantity: 1,
                            shown_minor: 6000,
                        },
                        {
                            item_id: 'soap',
                            machine_id: null,
                            quantity: 1,
                            shown_minor: 1500,
                        },
                    ],
                },
            },
        ]);
    });

    it('shows a server error on its line', () => {
        state.errors = {
            'lines.0.item_id': 'Price changed from ₱60.00 to ₱70.00.',
            _code: 'price_changed',
        };
        sale();
        const line = screen.getAllByRole('listitem')[0];
        expect(
            within(line).getByText('Price changed from ₱60.00 to ₱70.00.'),
        ).toBeTruthy();
    });

    it('asks for the GCash reference only for GCash', () => {
        sale();
        expect(screen.queryByLabelText(/gcash reference/i)).toBeNull();
        act(() => {
            fireEvent.click(screen.getByRole('radio', { name: 'GCash' }));
        });
        expect(screen.getByLabelText(/gcash reference/i)).toBeTruthy();
    });

    it('disables the button while the sale is on its way', () => {
        state.processing = true;
        sale();
        const button = screen.getByRole('button', {
            name: 'Recording…',
        }) as HTMLButtonElement;
        expect(button.disabled).toBe(true);
    });
});
