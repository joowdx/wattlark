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
import Catalogue from '@/pages/Catalogue';
import type { CatalogueItem, PackagePart } from '@/types';
import { inShop, item, wideWindow } from './setupPages';

// A package on Prices and in the item's form (018 US1). Inertia's `<Form>` is stood in for by one
// that keeps what was sent and answers with `wire.errors`; `router.patch` keeps its visit.

type Visit = {
    onStart?: () => void;
    onSuccess?: () => void;
    onError?: (errors: Record<string, string>) => void;
    onFinish?: () => void;
};

const wire = vi.hoisted(() => ({
    sent: [] as Record<string, unknown>[],
    errors: {} as Record<string, string>,
    patched: [] as { data: object; visit: object }[],
}));

vi.mock('@inertiajs/react', async () => {
    const { useState } = await import('react');
    const { inertia } = await import('./setupPages');

    return {
        ...inertia,
        router: {
            patch: (_: string, data: object, visit: Visit) => {
                wire.patched.push({ data, visit });
                visit.onStart?.();
            },
        },
        Form: ({
            children,
            transform = (data) => data,
            onError,
        }: {
            children: (state: object) => ReactNode;
            transform?: (data: object) => object;
            onError?: (errors: object) => void;
        }) => {
            const [errors, setErrors] = useState({});
            const send = (e: FormEvent<HTMLFormElement>) => {
                e.preventDefault();
                const typed = Object.fromEntries(new FormData(e.currentTarget));
                wire.sent.push({ ...transform(typed) });
                setErrors(wire.errors);
                onError?.(wire.errors);
            };

            return (
                <form onSubmit={send}>
                    {children({ errors, processing: false })}
                </form>
            );
        },
    };
});

const sold = (
    id: string,
    kind: CatalogueItem['kind'],
    name: string,
    pesos: number,
    more: Partial<CatalogueItem> = {},
) =>
    item({
        id,
        kind,
        name,
        price: { minor: pesos * 100, text: `₱${pesos}.00` },
        ...more,
    });
const one = (id: string, quantity = 1): PackagePart => ({
    name: null,
    quantity,
    items: [id],
    usual: id,
});
const packaged = (pesos: number, parts: PackagePart[], name = 'Standard') =>
    sold(`package-${name}`, 'package', name, pesos, {
        icon: 'package',
        colour: 7,
        parts,
    });

const ITEMS = [
    sold('ariel', 'product', 'Ariel', 20, { unit: 'sachet', on_hand: 9 }),
    sold('dry', 'dryer', 'Dry', 60),
    sold('folding', 'service', 'Folding', 40),
    sold('ironing', 'service', 'Ironing', 50, { active: false }),
    sold('surf', 'product', 'Surf', 22, { unit: 'sachet', on_hand: 9 }),
    sold('tide', 'product', 'Tide', 25, { unit: 'sachet', on_hand: 9 }),
    sold('wash', 'washer', 'Wash', 60),
];
const STANDARD = [one('wash'), one('dry'), one('ariel')];

beforeEach(() => {
    wire.sent.length = 0;
    wire.patched.length = 0;
    wire.errors = {};
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

function prices(...packages: CatalogueItem[]) {
    render(
        <Catalogue
            queues={[]}
            families={[]}
            items={[...ITEMS, ...packages]}
            kinds={['package', 'washer', 'dryer', 'service', 'product']}
            pictures={{
                icons: {
                    service: [{ icon: 'stars', name: 'Stars' }],
                    product: [{ icon: 'sachet', name: 'Sachet' }],
                },
                colours: [
                    { colour: 7, name: 'Orange' },
                    { colour: 4, name: 'Lime' },
                ],
            }}
            suggested_colour={4}
        />,
    );
}

const press = (name: string) =>
    fireEvent.click(screen.getByRole('button', { name }));
const pressAdd = () => press('Add an item');
const field = (name: string) =>
    screen.getByRole<HTMLInputElement>('textbox', { name });
const type = (name: string, value: string) =>
    fireEvent.change(field(name), { target: { value } });
const part = (at: number) =>
    screen.getByRole('combobox', { name: `Item ${at}` });
const pick = (at: number, name: string) => {
    fireEvent.click(part(at));
    fireEvent.click(screen.getByRole('option', { name: new RegExp(name) }));
};
const offered = (at: number) => {
    fireEvent.click(part(at));

    return screen.getAllByRole('option').map((o) => o.textContent);
};

/** The form for a new package with Wash, Dry and Ariel in it. */
function addStandard() {
    prices();
    press('Add item');
    pressAdd();
    pressAdd();
    pressAdd();
    pick(1, 'Wash');
    pick(2, 'Dry');
    pick(3, 'Ariel');
}

/** The form for a package that is on the list. */
function edit(pesos: number, parts = STANDARD) {
    prices(packaged(pesos, parts));
    press('Edit Standard');
}

const answer = (how: (visit: Visit) => void) =>
    act(() => {
        const { visit } = wire.patched.at(-1)! as { visit: Visit };
        how(visit);
        visit.onFinish?.();
    });

describe('the form of a package', () => {
    it('f018 AS1-1 asks for a name, a price, what is in it and a color', () => {
        prices();
        press('Add item');

        expect(
            screen.getByRole('combobox', { name: 'Sold for' }).textContent,
        ).toBe('Package');
        expect(field('Name').value).toBe('');
        expect(field('Price').value).toBe('');
        expect(
            screen.getByRole('group', { name: 'What is in it' }),
        ).toBeTruthy();
        expect(
            screen.getByText('Nothing yet. Add at least two things.'),
        ).toBeTruthy();
        expect(screen.getByRole('radiogroup', { name: 'Color' })).toBeTruthy();
        expect(screen.queryByRole('radiogroup', { name: 'Icon' })).toBeNull();
        expect(
            screen
                .getByRole('radio', { name: 'Lime' })
                .getAttribute('aria-checked'),
        ).toBe('true');
        expect(
            document.querySelector(
                '[data-part=picture] [data-picture=package]',
            ),
        ).toBeTruthy();
    });

    it('f018 AS1-1 another kind keeps the name and price and has no parts', () => {
        prices();
        press('Add item');
        type('Name', 'Starch');
        type('Price', '15');
        fireEvent.click(screen.getByRole('combobox', { name: 'Sold for' }));
        fireEvent.click(screen.getByRole('option', { name: 'Service' }));
        press('Add the item');

        expect(screen.queryByText('What is in it')).toBeNull();
        expect(wire.sent[0]).toMatchObject({ name: 'Starch', price: '15' });
        expect(wire.sent[0]).not.toHaveProperty('parts');
    });

    it('f018 AS1-1 offers what is on the list, not packages, retired items or one already in it', () => {
        prices(packaged(140, STANDARD));
        press('Add item');
        pressAdd();
        pick(1, 'Wash');
        pressAdd();
        pick(2, 'Dry');

        expect(offered(2)).toEqual([
            'Dry · ₱60.00',
            'Folding · ₱40.00',
            'Ariel · ₱20.00',
            'Surf · ₱22.00',
            'Tide · ₱25.00',
        ]);
    });

    it('f018 AS1-2 the price follows the parts and nothing is sent before Save', () => {
        addStandard();
        expect(field('Price').value).toBe('140.00');
        expect(
            screen.getByText('The items cost this separately.'),
        ).toBeTruthy();

        type('How many of Wash', '2');
        expect(field('Price').value).toBe('200.00');
        press('Remove Ariel');
        expect(field('Price').value).toBe('180.00');
        expect(wire.sent).toEqual([]);

        type('Name', 'Standard');
        press('Add the item');
        expect(wire.sent).toEqual([
            {
                add_ons: [],
                left_out: [],
                kind: 'package',
                name: 'Standard',
                price: '180.00',
                colour: '4',
                parts: [one('wash', 2), one('dry')],
            },
        ]);
    });

    it('f018 AS1-3 a typed price stays and the text says how much more or less', () => {
        addStandard();
        type('Price', '130');
        expect(
            screen.getByText(
                'The items cost ₱140.00 separately, ₱10.00 more than the package.',
            ),
        ).toBeTruthy();

        type('How many of Wash', '2');
        expect(field('Price').value).toBe('130');
        expect(
            screen.getByText(
                'The items cost ₱200.00 separately, ₱70.00 more than the package.',
            ),
        ).toBeTruthy();

        type('How many of Wash', '1');
        type('Price', '150');
        expect(
            screen.getByText(
                'The items cost ₱140.00 separately, ₱10.00 less than the package.',
            ),
        ).toBeTruthy();

        type('Price', '');
        expect(
            screen.getByText('The items cost ₱140.00 separately.'),
        ).toBeTruthy();
    });

    it('f018 AS1-4 Use ₱140.00 sets the price, which follows the parts again', () => {
        addStandard();
        type('Price', '130');
        press('Use ₱140.00');

        expect(field('Price').value).toBe('140.00');
        expect(document.activeElement).toBe(field('Price'));
        expect(screen.queryByRole('button', { name: /^Use/ })).toBeNull();
        type('How many of Dry', '2');
        expect(field('Price').value).toBe('200.00');
    });

    it('f018 AS1-4 an edited package follows only if its price was the sum', () => {
        edit(140);
        type('How many of Wash', '2');
        expect(field('Price').value).toBe('200.00');
        cleanup();

        edit(130);
        expect(field('Price').value).toBe('130.00');
        type('How many of Wash', '2');
        expect(field('Price').value).toBe('130.00');
        press('Save');
        expect(wire.sent[0]).toMatchObject({
            price: '130.00',
            parts: [one('wash', 2), one('dry'), one('ariel')],
        });
    });

    it('a part whose item is retired since stays as it is until it is changed', () => {
        edit(110, [one('wash'), one('ironing')]);

        expect(part(2).textContent).toBe('Ironing · ₱50.00');
    });

    it('the focus goes to an added part, and from a removed one to the next or the button', () => {
        prices();
        press('Add item');
        pressAdd();
        expect(document.activeElement).toBe(part(1));
        pressAdd();
        expect(document.activeElement).toBe(part(2));
        pick(1, 'Wash');
        pick(2, 'Dry');

        press('Remove Wash');
        expect(document.activeElement).toBe(
            screen.getByRole('button', { name: 'Remove Dry' }),
        );
        press('Remove Dry');
        expect(document.activeElement).toBe(
            screen.getByRole('button', { name: 'Add an item' }),
        );
    });

    it('a package with everything removed is sent as empty, for the server to refuse', () => {
        edit(140, [one('wash')]);
        press('Remove Wash');
        wire.errors = { parts: 'A package needs at least two things in it.' };
        press('Save');

        expect(wire.sent[0].parts).toEqual([]);
        expect(
            screen.getByText('A package needs at least two things in it.'),
        ).toBeTruthy();
    });

    it('a refused part says why in its own row, and takes it along when removed', () => {
        edit(140);
        type('How many of Dry', '');
        wire.errors = {
            'parts.0': 'Wash is retired.',
            'parts.1.quantity': 'Use a number from 1 to 99.',
        };
        press('Save');

        expect(wire.sent[0].parts).toEqual([
            one('wash'),
            one('dry', 0),
            one('ariel'),
        ]);
        const row = (at: number) => part(at).closest('li')!;
        expect(row(1).textContent).toContain('Wash is retired.');
        expect(row(2).textContent).toContain('Use a number from 1 to 99.');
        expect(field('How many of Dry').getAttribute('aria-invalid')).toBe(
            'true',
        );

        press('Remove Wash');
        expect(screen.queryByText('Wash is retired.')).toBeNull();
        expect(row(1).textContent).toContain('Use a number from 1 to 99.');
        expect(row(2).textContent).not.toContain('Use a number');
    });
});

describe('Prices', () => {
    const choice: PackagePart = {
        name: 'Detergent',
        quantity: 1,
        items: ['ariel', 'surf', 'tide'],
        usual: 'ariel',
    };
    const plain = (text: string | null) => text?.replaceAll('\u00a0', ' ');

    it('f018 AS1-9 a package has its contents and what they cost separately', () => {
        prices(packaged(130, [one('wash'), one('dry', 2), choice]));
        const row = screen.getByRole('row', { name: /Standard/ });

        expect(within(row).getByText('Package')).toBeTruthy();
        expect(within(row).getByText('₱130.00')).toBeTruthy();
        expect(row.querySelector('[data-picture=package]')).toBeTruthy();
        expect(plain(row.textContent)).toContain(
            '1 × Wash, 2 × Dry, 1 × Detergent (Ariel, Surf or Tide)',
        );
        expect(within(row).getByText('₱200.00 separately')).toBeTruthy();
    });

    it('f018 AS1-9 the row of a narrow window says the same', () => {
        vi.stubGlobal('matchMedia', (media: string) => ({
            ...wideWindow(media),
            matches: false,
        }));
        prices(packaged(130, STANDARD));
        const row = screen
            .getAllByRole('listitem')
            .find((r) => r.id === 'item-package-Standard')!;

        expect(within(row).getByText('Package')).toBeTruthy();
        expect(plain(row.textContent)).toContain(
            '1 × Wash, 1 × Dry, 1 × Ariel',
        );
        expect(within(row).getByText('₱140.00 separately')).toBeTruthy();
    });

    it('f018 AS1-9 a refused retire is said in the question that asked, with only Close left', () => {
        const why =
            'Wash is in Standard and Full. Change those packages first.';
        prices(packaged(140, STANDARD));
        press('Retire Wash');
        press('Retire');
        answer((visit) => visit.onError?.({ active: why }));

        const question = screen.getByRole('alertdialog', {
            name: 'Wash was not retired',
        });
        expect(within(question).getByRole('alert').textContent).toBe(why);
        const left = within(question).getAllByRole('button');
        expect(left.map((b) => b.textContent)).toEqual(['Close']);
        expect(document.activeElement).toBe(left[0]);

        press('Close');
        expect(screen.queryByRole('alertdialog')).toBeNull();
    });

    it('a retire closes when it is saved, and can be sent again when it did not arrive', () => {
        prices();
        press('Retire Wash');
        press('Retire');
        answer(() => {});
        press('Retire');
        expect(wire.patched).toHaveLength(2);
        answer((visit) => visit.onSuccess?.());

        expect(screen.queryByRole('alertdialog')).toBeNull();
    });

    it('a refused put back says why on the page until the next one starts', () => {
        const why =
            'Folding is retired. Put it back or change what is in Standard first.';
        prices({ ...packaged(140, STANDARD), active: false });
        fireEvent.click(screen.getByRole('radio', { name: /Retired/ }));
        press('Put back Standard');
        answer((visit) =>
            visit.onError?.({ active: why, _code: 'parts_retired' }),
        );
        expect(screen.getByRole('alert').textContent).toBe(why);

        press('Put back Standard');
        expect(screen.queryByRole('alert')).toBeNull();
    });
});
