import {
    act,
    cleanup,
    fireEvent,
    screen,
    waitFor,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Family } from '@/lib/variants';
import type { CatalogueItem, NamedUse, PackagePart, UsedBy } from '@/types';
import { inShop, server } from './setupPages';
import {
    fakeLayout,
    narrowWindow,
    says,
    showForm,
    showPrices,
    sold,
} from './soldForm';
import {
    FAMILIES,
    fill,
    press,
    send,
    table,
    type,
    VARIED,
} from './variantForm';

// What items use, set in the form of an item and seen on Prices (027 US1, US4 and US6).

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    server.sent = {};
    inShop();
    fakeLayout();
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const sachet = (amount = 1): NamedUse => ({
    item_id: 'ariel',
    name: 'Ariel',
    unit: 'sachet',
    amount,
});
const ml = (amount: number): NamedUse => ({
    item_id: 'cleaner',
    name: 'Shoe Cleaner',
    unit: 'ml',
    amount,
});
const user = (
    item_id: string,
    name: string,
    amount: number,
    family: UsedBy['family'] = null,
): UsedBy => ({ item_id, name, amount, family });

const SHOES: Family = {
    id: 'shoes',
    name: 'Shoe Cleaning',
    options: [
        {
            id: 'type',
            name: 'Type',
            values: ['Basic', 'Deep', 'Premium', 'Quick'].map((name) => ({
                id: name.toLowerCase(),
                name,
            })),
        },
    ],
};
const shoe = (name: string, uses: NamedUse[], more = {}) =>
    sold(name.toLowerCase(), `Shoe Cleaning, ${name}`, 'service', 299, {
        family: 'shoes',
        values: [name.toLowerCase()],
        uses,
        ...more,
    });

const WASH = sold('wash', 'Wash', 'washer', 60);
const ARIEL = sold('ariel', 'Ariel', 'product', 12, {
    unit: 'sachet',
    on_hand: 24,
});
const CLEANER = sold('cleaner', 'Shoe Cleaner', 'product', 0, {
    unit: 'ml',
    on_hand: 5_500,
    sold: 'not_sold',
    price: null,
});
const PARTS: PackagePart[] = [
    { name: null, quantity: 1, items: ['wash'], usual: 'wash' },
    {
        name: 'Detergent',
        quantity: 1,
        items: ['ariel', 'soak'],
        usual: 'ariel',
    },
];
const FULL = sold('full', 'Full', 'package', 190, { parts: PARTS });
const SOAK = sold('soak', 'Soak', 'service', 20, { uses: [sachet(2)] });
const ITEMS = [
    FULL,
    WASH,
    SOAK,
    shoe('Basic', [ml(20)]),
    shoe('Deep', [ml(30)]),
    shoe('Premium', []),
    shoe('Quick', [ml(7)], { active: false }),
    ARIEL,
    CLEANER,
    sold('gone', 'Old soap', 'product', 5, { active: false }),
];

/** The price list with other things known of some of its items. */
const having = (more: Record<string, Partial<CatalogueItem>>) =>
    ITEMS.map((item) => ({ ...item, ...more[item.id] }));
const edit = (id: string, items = ITEMS) => {
    const item = items.find((i) => i.id === id)!;
    showForm([item.kind], item, items, [SHOES]);
};
const usesField = () => screen.queryByRole('group', { name: 'Uses' });
const amounts = () =>
    within(usesField()!)
        .queryAllByRole<HTMLInputElement>('textbox')
        .map(({ value }) => value);
const add = (product: string) => {
    press('Add a product');
    fireEvent.click(
        screen.getByRole('option', { name: new RegExp(`^${product}`) }),
    );
};
const marked = () =>
    within(usesField()!)
        .getAllByRole('textbox')
        .map((i) => i.getAttribute('aria-invalid') === 'true');

describe('f027 AS1-1 what an item uses', () => {
    it.each(['washer', 'dryer', 'service'] as const)(
        'f027 AS1-1 is empty for a new %s',
        (kind) => {
            showForm([kind], undefined, ITEMS);
            expect(amounts()).toEqual([]);
            expect(send('Add the item').uses).toEqual([]);
        },
    );

    it('f027 AS1-1 is any number of products, each with an amount and its unit', async () => {
        edit('wash');
        press('Add a product');
        const options = () =>
            screen.getAllByRole('option').map((o) => o.textContent);
        // What is retired is not there; what is not sold is.
        expect(options()).toEqual(['Arielsachet', 'Shoe Cleanerml']);
        fireEvent.change(screen.getByPlaceholderText('Search…'), {
            target: { value: 'shoe' },
        });
        expect(options()).toEqual(['Shoe Cleanerml']);
        fireEvent.click(screen.getByRole('option'));

        const amount = screen.getByRole('textbox', {
            name: 'Amount of Shoe Cleaner, in ml',
        });
        await waitFor(() => expect(document.activeElement).toBe(amount));
        expect(usesField()!.textContent).toContain('5,500 ml on hand');
        type('Amount of Shoe Cleaner, in ml', '20');
        add('Ariel');
        expect(send().uses).toEqual([
            { item_id: 'cleaner', amount: 20 },
            { item_id: 'ariel', amount: 1 },
        ]);
    });

    it('f027 AS1-1 is taken out again', () => {
        edit('soak');
        press('Remove Ariel');
        expect(document.activeElement?.textContent).toBe('Add a product');
        expect(send().uses).toEqual([]);
    });

    it('f027 AS1-1 a refusal is beside the product, wherever it is now', () => {
        edit('soak');
        add('Shoe Cleaner');
        type(/^Amount of Shoe Cleaner/, 'x');
        expect(send().uses).toEqual([
            { item_id: 'ariel', amount: 2 },
            { item_id: 'cleaner', amount: -1 },
        ]);
        const refused = 'Type a whole number from 1 to 100,000.';
        act(() => server.refuse({ 'uses.1.amount': refused }));
        expect(marked()).toEqual([false, true]);

        press('Remove Ariel');
        expect(marked()).toEqual([true]);
        expect(says(within(usesField()!).getByRole('textbox'))).toBe(refused);
    });
});

describe('f027 AS1-2 what has no Uses', () => {
    it('f027 AS1-2 a product has none, and a package only the ticks of its parts', () => {
        showForm(['product'], undefined, ITEMS);
        expect(usesField()).toBeNull();
        expect(send('Add the item')).not.toHaveProperty('uses');
        cleanup();

        edit('full');
        expect(screen.queryByText('Add a product')).toBeNull();
        expect(send()).not.toHaveProperty('uses');
    });
});

describe('f027 AS1-3 the amounts of variants', () => {
    const same = () => screen.getByRole('switch', { name: /Same for all/ });

    it('f027 AS1-3 open with what each on sale uses, and are sent for all', () => {
        edit('deep');
        expect(same().getAttribute('aria-checked')).toBe('false');
        expect(amounts()).toEqual(['20', '30', '0']);
        expect(usesField()!.textContent).toContain('Not used');

        type('Amount of Shoe Cleaner for Premium, in ml', '40');
        type('Amount of Shoe Cleaner for Basic, in ml', '');
        // The one that is off keeps its own.
        expect(send().uses).toEqual([
            { item_id: 'cleaner', amounts: [null, 30, 40, 7] },
        ]);
    });

    it('f027 AS1-3 can be one amount for all', () => {
        edit('deep');
        fireEvent.click(same());
        expect(amounts()).toEqual(['20']);
        expect(send().uses).toEqual([{ item_id: 'cleaner', amount: 20 }]);
    });

    it('f027 AS1-3 of an item that gets variants start with what it used', () => {
        edit('soak');
        fireEvent.click(screen.getByRole('switch', { name: 'Variants' }));
        fill(1, 'Size', 'Small', 'Large');
        expect(send().uses).toEqual([{ item_id: 'ariel', amount: 2 }]);

        fireEvent.click(same());
        expect(amounts()).toEqual(['2', '2']);
        type('Amount of Ariel for Large, in sachet', '3');
        expect(send().uses).toEqual([{ item_id: 'ariel', amounts: [2, 3] }]);
    });

    it('f027 AS1-3 stay with their variant when it gets another option', () => {
        edit('deep');
        press('Add another option');
        fill(2, 'Colour', 'White', 'Black');
        expect(amounts().slice(0, 6)).toEqual([
            '20',
            '20',
            '30',
            '30',
            '0',
            '0',
        ]);
    });

    it('f027 AS1-3 a refusal is at its variant, or at all of them', () => {
        edit('deep');
        send();
        act(() => server.refuse({ 'uses.0.amounts.1': 'Type a number.' }));
        expect(marked()).toEqual([false, true, false]);
        // It stays with the one that was sent, when there are others before it.
        fireEvent.click(screen.getByRole('switch', { name: 'Basic on sale' }));
        expect(marked()).toEqual([true, false]);

        act(() => server.refuse({ 'uses.0.amounts': 'At least one.' }));
        expect(marked()).toEqual([true, true]);
        expect(usesField()!.textContent).toContain('At least one.');
    });
});

const row = (id: string) => document.getElementById(`item-${id}`)!;
const usesLines = (id: string) =>
    [...row(id).querySelectorAll('p')]
        .map((p) => p.textContent)
        .filter((text) => /^(Uses|Leaves out) /.test(text));

describe.each([
    ['wide', undefined],
    ['narrow', narrowWindow],
])('f027 AS1-4 what items use, on a %s Prices', (_, media) => {
    beforeEach(() => {
        if (media) {
            vi.stubGlobal('matchMedia', media);
        }
    });

    it('f027 AS1-4 is under their names, by variant where it differs', () => {
        showPrices(ITEMS, [SHOES]);
        expect(usesLines('soak')).toEqual(['Uses 2 sachet Ariel']);
        expect(usesLines('shoes')).toEqual([
            'Uses Shoe Cleaner: 20 ml Basic, 30 ml Deep',
        ]);
        expect(usesLines('wash')).toEqual([]);
    });

    it('f027 AS4-5 what a package leaves out is under its name', () => {
        showPrices(
            having({
                full: { left_out: [{ part: 'soak', item_id: 'ariel' }] },
            }),
            [SHOES],
        );
        expect(usesLines('full')).toEqual(['Leaves out Ariel of Soak']);
    });
});

const FAMILY = { id: 'shoes', name: 'Shoe Cleaning' };
const SHOE_USERS = [
    user('basic', 'Shoe Cleaning, Basic', 20, FAMILY),
    user('deep', 'Shoe Cleaning, Deep', 30, FAMILY),
];

describe('f027 AS1-6 turning off a variant that is used', () => {
    const shoes = { id: 'shoes', name: 'Shoe Cleaning' };
    const using: Record<string, Partial<CatalogueItem>> = {
        small: { used_by: [user('wash', 'Wash', 1)] },
        large: {
            used_by: [
                user('soak', 'Soak', 2),
                user('deep', 'Shoe Cleaning, Deep', 1, shoes),
                user('premium', 'Shoe Cleaning, Premium', 1, shoes),
            ],
        },
    };
    const open = (more = using) => {
        const items = VARIED.map((i) => ({ ...i, ...more[i.id] }));
        showForm(
            ['product'],
            items.find(({ id }) => id === 'small'),
            items,
            FAMILIES,
        );
    };
    const turn = (name: string) =>
        within(table()).getByRole('switch', { name: `${name} on sale` });
    const notes = () =>
        within(table())
            .queryAllByText(/no more\.$/)
            .map((note) => note.textContent);
    const described = (of: HTMLElement) =>
        document.getElementById(of.getAttribute('aria-describedby') ?? '')
            ?.textContent;

    it('f027 AS1-6 names what uses that variant, with its switch', () => {
        open();
        expect(notes()).toEqual([]);
        expect(turn('100 ml').hasAttribute('aria-describedby')).toBe(false);

        fireEvent.click(turn('100 ml'));
        expect(notes()).toEqual(['Wash uses it. It will use it no more.']);
        expect(described(turn('100 ml'))).toBe(notes()[0]);
        expect(turn('200 ml').hasAttribute('aria-describedby')).toBe(false);

        fireEvent.click(turn('200 ml'));
        expect(described(turn('200 ml'))).toBe(
            'Soak and Shoe Cleaning use it. They will use it no more.',
        );
    });

    it('f027 AS1-6 says nothing once it is on again', () => {
        open();
        fireEvent.click(turn('100 ml'));
        fireEvent.click(turn('100 ml'));

        expect(notes()).toEqual([]);
        expect(turn('100 ml').hasAttribute('aria-describedby')).toBe(false);
    });

    it('f027 AS1-6 says nothing of a variant that nothing uses, or that was off', () => {
        open({ small: {}, large: { ...using.large, active: false } });
        fireEvent.click(turn('100 ml'));
        expect(notes()).toEqual([]);

        fireEvent.click(turn('200 ml'));
        fireEvent.click(turn('200 ml'));
        expect(notes()).toEqual([]);
        expect(turn('200 ml').hasAttribute('aria-describedby')).toBe(false);
    });
});

describe('f027 AS1-6 retiring a product that is used', () => {
    const question = (items: CatalogueItem[], name: string) => {
        showPrices(items, [SHOES]);
        press(`Retire ${name}`);

        return screen.getByRole('alertdialog').textContent;
    };

    it('f027 AS1-6 first names what uses it, once for all its variants', () => {
        expect(
            question(
                having({
                    ariel: {
                        used_by: [user('soak', 'Soak', 2), ...SHOE_USERS],
                    },
                }),
                'Ariel',
            ),
        ).toMatch(
            /Retire Ariel\?Soak and Shoe Cleaning use it\. They will use it no more\.The counter stops/,
        );
    });

    it('f027 AS1-6 and of one that is not sold nothing about the counter', () => {
        expect(
            question(
                having({ cleaner: { used_by: [user('soak', 'Soak', 2)] } }),
                'Shoe Cleaner',
            ),
        ).toMatch(
            /Soak uses it\. It will use it no more\.You can put it back on the list later\./,
        );
    });

    it('f027 AS1-6 asks as before when nothing uses it', () => {
        expect(question(ITEMS, 'Ariel')).toMatch(
            /Retire Ariel\?The counter stops offering it\./,
        );
    });
});

describe('f027 AS1-7 what uses a product', () => {
    const users = () =>
        within(screen.getByRole('region', { name: 'Used by' }))
            .queryAllByRole('listitem')
            .map((li) => li.textContent);

    it('f027 AS1-7 is named with the amounts, once for all its variants', () => {
        const items = having({
            cleaner: { used_by: [...SHOE_USERS, user('wash', 'Wash', 5)] },
        });
        edit('cleaner', items);
        expect(users()).toEqual([
            'Shoe Cleaning20 ml Basic, 30 ml Deep',
            'Wash5 ml',
        ]);
    });

    it('f027 AS1-7 says of which variant of a product', () => {
        const spray: Family = {
            id: 'spray',
            name: 'Spray',
            options: [
                {
                    id: 'size',
                    name: 'Size',
                    values: [
                        { id: 's', name: 'Small' },
                        { id: 'l', name: 'Large' },
                    ],
                },
            ],
        };
        const of = (id: string, name: string, used_by: UsedBy[]) =>
            sold(id, `Spray, ${name}`, 'product', 10, {
                family: 'spray',
                values: [id],
                unit: 'ml',
                used_by,
            });
        const items = [
            WASH,
            of('s', 'Small', []),
            of('l', 'Large', [user('wash', 'Wash', 5)]),
        ];
        showForm(['product'], items[1], items, [spray]);
        expect(users()).toEqual(['WashLarge: 5 ml']);
    });

    it('f027 AS1-7 or it says that nothing uses it yet', () => {
        edit('ariel');
        expect(screen.getByText(/^Nothing uses it yet\./)).toBeTruthy();
        cleanup();
        // One that is being added cannot be used.
        showForm(['product'], undefined, ITEMS);
        expect(screen.queryByRole('region', { name: 'Used by' })).toBeNull();
    });
});

const tick = (part: string) =>
    within(screen.getByRole('group', { name: part })).getByRole('checkbox');
const ticked = (part: string) => tick(part).getAttribute('aria-checked');

describe('f027 AS4-1 what a package uses', () => {
    const items = having({ wash: { uses: [sachet()] } });

    it('f027 AS4-1 is ticked for each part and pick, and can be left out', () => {
        edit('full', items);
        const soak = 'Soak, when picked as detergent';
        expect([ticked('Wash'), ticked(soak)]).toEqual(['true', 'true']);

        fireEvent.click(tick('Wash'));
        expect(screen.getByRole('checkbox', { name: 'Ariel Left out' })).toBe(
            tick('Wash'),
        );
        expect(send().left_out).toEqual([{ part: 'wash', item_id: 'ariel' }]);

        fireEvent.click(tick('Wash'));
        expect(send().left_out).toEqual([]);
    });

    it('f027 AS4-1 opens with what is left out, and forgets it with the part', () => {
        const left_out = [{ part: 'soak', item_id: 'ariel' }];
        edit(
            'full',
            items.map((i) => (i.id === 'full' ? { ...i, left_out } : i)),
        );
        expect(ticked('Soak, when picked as detergent')).toBe('false');
        expect(send().left_out).toEqual(left_out);
        press('Remove Detergent');
        expect(send().left_out).toEqual([]);
    });

    it('f027 AS4-1 says when nothing in it uses a product', () => {
        edit('full', having({ soak: { uses: [] } }));
        expect(screen.getByText('Nothing in it uses a product.')).toBeTruthy();
    });
});

describe('f027 AS4-3 a part that starts to use a product', () => {
    const question = /Full also has a detergent\. Leave Ariel out there\?/;
    const asks = () => screen.queryByText(question);
    const editing = (name: string) =>
        screen.queryByRole('dialog', { name: `Edit ${name}` });

    beforeEach(() => {
        showPrices(ITEMS, [SHOES]);
    });

    it('f027 AS4-3 names the package, and one button saves and opens it', () => {
        press('Edit Wash');
        expect(asks()).toBeNull();
        add('Ariel');
        expect(asks()).toBeTruthy();

        press('Save and open Full');
        expect(server.sent.uses).toEqual([{ item_id: 'ariel', amount: 1 }]);
        expect(editing('Wash')).toBeTruthy();
        act(() => server.save({}));
        expect(editing('Wash')).toBeNull();
        expect(editing('Full')).toBeTruthy();
        expect(
            screen.getByRole<HTMLInputElement>('textbox', { name: 'Name' })
                .value,
        ).toBe('Full');
    });

    it('f027 AS4-3 stays when it is refused, and then opens nothing by itself', () => {
        press('Edit Wash');
        add('Ariel');
        press('Save and open Full');
        act(() => server.refuse({ name: 'Type a name.' }));
        expect(editing('Wash')).toBeTruthy();

        press('Save');
        act(() => server.save({}));
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('f027 AS4-3 opens nothing by itself after it did not arrive', () => {
        press('Edit Wash');
        add('Ariel');
        press('Save and open Full');
        act(() => server.lose());
        expect(editing('Wash')).toBeTruthy();

        press('Save');
        act(() => server.save({}));
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('f027 AS4-3 opens the package when the second try arrives', () => {
        press('Edit Wash');
        add('Ariel');
        press('Save and open Full');
        act(() => server.lose());
        press('Save and open Full');
        act(() => server.save({}));
        expect(editing('Full')).toBeTruthy();
    });

    it('f027 AS4-3 does not ask about what it used before', () => {
        press('Edit Soak');
        expect(asks()).toBeNull();
        add('Shoe Cleaner');
        expect(
            screen.getByText(/Full also has a detergent\. Leave Shoe Cleaner/),
        ).toBeTruthy();
    });
});

describe('f027 AS6-1 what a product comes in', () => {
    const name = 'Name of the pack';

    it('f027 AS6-1 has a name and how many, and says what one is', () => {
        edit('cleaner');
        expect(send().pack).toBeNull();
        type(name, 'jug');
        type('How many in one', '4000');
        expect(screen.getByText('1 jug is 4,000 ml')).toBeTruthy();
        fireEvent.change(screen.getByLabelText('Counted by the'), {
            target: { value: 'cc' },
        });
        expect(screen.getByText('1 jug is 4,000 cc')).toBeTruthy();
        expect(send().pack).toEqual({ name: 'jug', units: 4000 });
    });

    it('f027 AS6-1 opens with the stored one, and half of it is refused', () => {
        const items = having({ cleaner: { pack: { name: 'jug', units: 9 } } });
        edit('cleaner', items);
        type('How many in one', '');
        expect(send().pack).toEqual({ name: 'jug', units: 0 });
        const refused = 'Type a name and how many it holds.';
        act(() => server.refuse({ pack: refused }));
        expect(says(screen.getByRole('textbox', { name }))).toBe(refused);
    });

    it('f027 AS6-1 only a product has it', () => {
        edit('wash');
        expect(screen.queryByRole('textbox', { name })).toBeNull();
        expect(send()).not.toHaveProperty('pack');
    });
});
