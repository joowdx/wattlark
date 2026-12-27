import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { FormEvent, ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import ItemForm from '@/components/ItemForm';
import type { CatalogueItem, ItemKind, PictureChoices } from '@/types';

// The icon and colour of a service or product, chosen in the item's form (016 US2, US3). Inertia's
// `<Form>` is stood in for by one that keeps what was sent and answers with `wire.errors`.

const wire = vi.hoisted(() => ({
    sent: [] as Record<string, unknown>[],
    errors: {} as Record<string, string>,
}));

vi.mock('@inertiajs/react', async () => {
    const { useState } = await import('react');

    return {
        Form: ({
            children,
            className,
        }: {
            children: (state: object) => ReactNode;
            className?: string;
        }) => {
            const [errors, setErrors] = useState({});
            const send = (e: FormEvent<HTMLFormElement>) => {
                e.preventDefault();
                wire.sent.push(
                    Object.fromEntries(new FormData(e.currentTarget)),
                );
                setErrors(wire.errors);
            };

            return (
                <form className={className} onSubmit={send}>
                    {children({ errors, processing: false })}
                </form>
            );
        },
    };
});

const pictures: PictureChoices = {
    icons: {
        service: [
            { icon: 'stars', name: 'Stars' },
            { icon: 'shoe', name: 'Shoe' },
        ],
        product: [
            { icon: 'sachet', name: 'Sachet' },
            { icon: 'soap', name: 'Soap bar' },
        ],
    },
    colours: [
        { colour: 12, name: 'Teal' },
        { colour: 0, name: 'Violet' },
        { colour: 1, name: 'Pink' },
        { colour: 4, name: 'Lime' },
    ],
};

beforeEach(() => {
    wire.sent.length = 0;
    wire.errors = {};
    vi.stubGlobal('matchMedia', (media: string) => ({
        media,
        matches: true,
        addEventListener: () => {},
        removeEventListener: () => {},
    }));
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

/** The form for a new item; the first of `kinds` is chosen when it opens. */
function add(...kinds: ItemKind[]) {
    render(
        <ItemForm
            queues={[]}
            onOpen={() => {}}
            families={[]}
            shopId="s1"
            kinds={kinds}
            pictures={pictures}
            suggestedColour={4}
            items={[]}
            currency="PHP"
            onClose={() => {}}
        />,
    );
}

/** The form for `item`, already on the list. */
function edit(item: Partial<CatalogueItem>) {
    render(
        <ItemForm
            queues={[]}
            onOpen={() => {}}
            families={[]}
            shopId="s1"
            kinds={['service', 'product']}
            pictures={pictures}
            suggestedColour={4}
            items={[]}
            currency="PHP"
            item={{
                id: 'i1',
                name: 'Shoe cleaning',
                kind: 'service',
                asks_photo: 'no',
                asks_name: 'no',
                queue_id: null,
                unit: null,
                low_stock: null,
                icon: 'shoe',
                colour: 1,
                active: true,
                price: { minor: 25_000, text: '₱250.00' },
                price_from_ms: 0,
                on_hand: null,
                low: false,
                ...item,
            }}
            onClose={() => {}}
        />,
    );
}

const group = (name: string) => screen.getByRole('radiogroup', { name });
const choice = (label: string, name: string) =>
    within(group(label)).getByRole('radio', { name });
const chosen = (label: string) =>
    within(group(label))
        .getAllByRole('radio', { checked: true })
        .map((r) => r.getAttribute('aria-label'));
const picture = () =>
    document.querySelector<HTMLElement>('[data-part=picture] [data-picture]')!;
const save = () =>
    fireEvent.click(screen.getByRole('button', { name: 'Save' }));
const send = () =>
    fireEvent.click(screen.getByRole('button', { name: 'Add the item' }));

describe('PicturePicker', () => {
    it('f016 AS2-3 the picture changes at once to what is chosen and will be saved', () => {
        add('service');
        const before = picture().outerHTML;

        fireEvent.click(choice('Icon', 'Shoe'));
        const shoe = picture().outerHTML;
        expect(shoe).not.toBe(before);

        fireEvent.click(choice('Color', 'Pink'));
        expect(picture().outerHTML).not.toBe(shoe);
        // The same drawing in the same colours as the chosen icon's button.
        expect(picture().style.backgroundImage).toBe(
            choice('Icon', 'Shoe').querySelector<HTMLElement>('[data-picture]')!
                .style.backgroundImage,
        );

        send();
        expect(wire.sent[0]).toMatchObject({ icon: 'shoe', colour: '1' });
    });

    it('f016 AS2-5 what the form shows as chosen is sent when neither is touched', () => {
        add('product');
        send();

        expect(chosen('Icon')).toEqual(['Sachet']);
        expect(chosen('Color')).toEqual(['Lime']);
        expect(wire.sent[0]).toMatchObject({ icon: 'sachet', colour: '4' });
    });

    it('f016 AS2-6 a new kind brings its own icons, with its plain one and colour chosen', () => {
        add('service', 'product');
        expect(chosen('Icon')).toEqual(['Stars']);
        expect(chosen('Color')).toEqual(['Teal']);
        fireEvent.click(choice('Icon', 'Shoe'));
        fireEvent.click(choice('Color', 'Pink'));

        fireEvent.click(screen.getByRole('combobox', { name: 'Sold for' }));
        fireEvent.click(screen.getByRole('option', { name: 'Product' }));

        expect(
            within(group('Icon'))
                .getAllByRole('radio')
                .map((r) => r.getAttribute('aria-label')),
        ).toEqual(['Sachet', 'Soap bar']);
        expect(chosen('Icon')).toEqual(['Sachet']);
        expect(chosen('Color')).toEqual(['Lime']);
    });

    it('f016 AS2-7 a refused form keeps the chosen icon and colour', () => {
        add('service');
        fireEvent.click(choice('Icon', 'Shoe'));
        fireEvent.click(choice('Color', 'Pink'));
        wire.errors = { price: 'Enter a price.' };
        send();

        expect(screen.getByText('Enter a price.')).toBeTruthy();
        expect(chosen('Icon')).toEqual(['Shoe']);
        expect(chosen('Color')).toEqual(['Pink']);
    });

    it('f016 AS2-8 a washer or dryer item has the machine picture and no choice', () => {
        for (const kind of ['washer', 'dryer'] as const) {
            add(kind);

            expect(
                screen.queryByRole('radiogroup', { name: 'Icon' }),
            ).toBeNull();
            expect(
                screen.queryByRole('radiogroup', { name: 'Color' }),
            ).toBeNull();
            expect(picture().dataset.picture).toBe(kind);
            send();
            expect(wire.sent.at(-1)).not.toHaveProperty('icon');
            expect(wire.sent.at(-1)).not.toHaveProperty('colour');
            cleanup();
        }
    });

    it('f016 FR-017 each choice has a name, and the chosen one a mark that is not a colour', () => {
        add('service');
        fireEvent.click(choice('Color', 'Pink'));

        for (const label of ['Icon', 'Color']) {
            for (const radio of within(group(label)).getAllByRole('radio')) {
                expect(radio.getAttribute('aria-label')).toBeTruthy();
            }
        }

        const ticked = within(group('Color'))
            .getAllByRole('radio')
            .filter((r) => r.querySelector('svg'));
        expect(ticked.map((r) => r.getAttribute('aria-label'))).toEqual([
            'Pink',
        ]);
        expect(screen.getByText('Pink')).toBeTruthy();
        expect(screen.getByText('Stars')).toBeTruthy();
    });

    it('f016 FR-005 pressing the chosen one again leaves it chosen', () => {
        add('service');
        fireEvent.click(choice('Icon', 'Stars'));

        expect(chosen('Icon')).toEqual(['Stars']);
    });

    it('a refused icon or colour says why beside it', () => {
        add('service');
        wire.errors = {
            icon: 'This icon is for products.',
            colour: 'Choose one of the colors shown.',
        };
        send();

        expect(screen.getByText('This icon is for products.')).toBeTruthy();
        expect(
            screen.getByText('Choose one of the colors shown.'),
        ).toBeTruthy();
    });

    it('f016 AS3-1 Edit shows the present icon and colour as chosen and sends another', () => {
        edit({});
        expect(chosen('Icon')).toEqual(['Shoe']);
        expect(chosen('Color')).toEqual(['Pink']);
        const before = picture().outerHTML;

        fireEvent.click(choice('Icon', 'Stars'));
        fireEvent.click(choice('Color', 'Violet'));
        expect(picture().outerHTML).not.toBe(before);
        save();
        expect(wire.sent[0]).toMatchObject({ icon: 'stars', colour: '0' });
    });

    it('f016 AS3-5 another name keeps the icon and colour the item has', () => {
        edit({ kind: 'product', icon: 'soap', colour: 0, unit: 'bar' });
        fireEvent.change(screen.getByRole('textbox', { name: 'Name' }), {
            target: { value: 'Soap' },
        });
        save();

        expect(wire.sent[0]).toMatchObject({
            name: 'Soap',
            icon: 'soap',
            colour: '0',
        });
    });

    it('f016 AS3-6 a retired item has the same choices', () => {
        edit({ active: false });
        fireEvent.click(choice('Color', 'Teal'));
        save();

        expect(wire.sent[0]).toMatchObject({ icon: 'shoe', colour: '12' });
    });

    it('f016 FR-002 a washer item has no choice in Edit either', () => {
        edit({ kind: 'washer', icon: null, colour: null });

        expect(screen.queryByRole('radiogroup', { name: 'Icon' })).toBeNull();
        expect(screen.queryByRole('radiogroup', { name: 'Color' })).toBeNull();
    });
});
