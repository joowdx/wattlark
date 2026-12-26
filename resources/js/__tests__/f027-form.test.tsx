import {
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
    within,
} from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import PackFields from '@/components/PackFields';
import LeaveOutThere from '@/components/uses/LeaveOutThere';
import PackageUses from '@/components/uses/PackageUses';
import RetireText from '@/components/uses/RetireText';
import UsedByList from '@/components/uses/UsedBy';
import UsesField from '@/components/uses/UsesField';
import UsesLines from '@/components/uses/UsesLines';
import { draftPack, sentPack } from '@/lib/packs';
import { draftUses, sentLeftOut, sentUses } from '@/lib/usesForm';
import type { DraftUse, VariantRow } from '@/lib/usesForm';
import { usersText } from '@/lib/usesText';
import type { CatalogueItem, LeftOut, PackagePart, UsedBy } from '@/types';
import { item } from './setupPages';

// What the owner sets about supplies (027 US1, US3, US4 and US6), in the parts of the item form.

afterEach(cleanup);

const product = (name: string, more: Partial<CatalogueItem> = {}) =>
    item({ id: name, name, kind: 'product', unit: 'sachet', ...more });
const ARIEL = product('Ariel', { on_hand: 24 });
const CLEANER = product('Shoe Cleaner', {
    unit: 'ml',
    on_hand: 5_500,
    sold: 'not_sold',
    price: null,
});
const GONE = product('Old soap', { active: false });
const WASH = item({ id: 'Wash', name: 'Wash', kind: 'washer' });
const usesAriel = {
    uses: [{ item_id: 'Ariel', name: 'Ariel', unit: 'sachet', amount: 1 }],
};
const ITEMS = [WASH, ARIEL, CLEANER, GONE];
const VARIANTS: VariantRow[] = [
    { key: 'b', name: 'Basic' },
    { key: 'd', name: 'Deep' },
    { key: 'p', name: 'Premium' },
];

const field = (name: string | RegExp) =>
    screen.getByRole<HTMLInputElement>('textbox', { name });
const type = (name: string | RegExp, value: string) =>
    fireEvent.change(field(name), { target: { value } });
const press = (name: string) =>
    fireEvent.click(screen.getByRole('button', { name }));

/** `now` has what the form would send. */
const now: { uses: DraftUse[] } = { uses: [] };

function Uses({
    start = [],
    variants,
    errors = {},
}: {
    start?: DraftUse[];
    variants?: VariantRow[];
    errors?: Record<string, string>;
}) {
    const [uses, setUses] = useState(start);
    const change = (to: DraftUse[]) => {
        now.uses = to;
        setUses(to);
    };

    return (
        <UsesField
            id="item"
            items={ITEMS}
            uses={uses}
            variants={variants}
            onChange={change}
            sent={start}
            errors={errors}
        />
    );
}

describe('f027 AS1-1 what an item uses', () => {
    it('f027 AS1-1 starts empty, and adds a product with an amount and its unit', async () => {
        render(<Uses />);
        expect(screen.queryAllByRole('textbox')).toEqual([]);

        press('Add a product');
        const options = () =>
            screen.getAllByRole('option').map((o) => o.textContent);
        expect(options()).toEqual(['Arielsachet', 'Shoe Cleanerml']);

        fireEvent.change(screen.getByPlaceholderText('Search…'), {
            target: { value: 'shoe' },
        });
        expect(options()).toEqual(['Shoe Cleanerml']);
        fireEvent.click(screen.getByRole('option'));

        const amount = field('Amount of Shoe Cleaner, in ml');
        expect(amount.value).toBe('1');
        expect(screen.getByText('5,500 ml on hand')).toBeTruthy();
        await waitFor(() => expect(document.activeElement).toBe(amount));

        type('Amount of Shoe Cleaner, in ml', '20');
        expect(sentUses(now.uses)).toEqual([
            { item_id: 'Shoe Cleaner', amount: 20 },
        ]);
    });

    it('f027 AS1-1 offers a product once, and takes it out again', () => {
        render(<Uses start={draftUses([{ key: 'w', ...usesAriel }])} />);
        press('Add a product');
        expect(screen.getAllByRole('option').map((o) => o.textContent)).toEqual(
            ['Shoe Cleanerml'],
        );
        fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });

        press('Remove Ariel');
        expect(now.uses).toEqual([]);
        expect(document.activeElement?.textContent).toBe('Add a product');
    });

    it('f027 AS1-1 shows what the server refused beside the product, wherever it is now', () => {
        const start = [
            ...draftUses([{ key: 'w', ...usesAriel }]),
            { item_id: 'Shoe Cleaner', same: true, amount: 'x', each: {} },
        ];
        const says = 'Type a whole number from 1 to 100,000.';
        render(<Uses start={start} errors={{ 'uses.1.amount': says }} />);
        press('Remove Ariel');

        const amount = field(/Shoe Cleaner/);
        expect(amount.getAttribute('aria-invalid')).toBe('true');
        expect(
            document.getElementById(amount.getAttribute('aria-describedby')!)
                ?.textContent,
        ).toBe(says);
        // The form puts the focus on it after a refusal.
        expect(amount.closest('[data-slot=field]')).toBeTruthy();
    });

    it('f027 AS1-1 never sends what cannot be read as nothing', () => {
        const typed = (amount: string) =>
            sentUses([{ item_id: 'a', same: true, amount, each: {} }])[0]
                .amount;
        expect(
            ['1', ' 5 ', '', '1.5', '-2', '999999999999'].map(typed),
        ).toEqual([1, 5, -1, -1, -1, 100_001]);
    });
});

describe('f027 AS1-3 the amounts of variants', () => {
    const cleaner = (amount: number) => [
        { item_id: 'Shoe Cleaner', name: 'Shoe Cleaner', unit: 'ml', amount },
    ];
    const DIFFERENT = draftUses([
        { key: 'b', uses: cleaner(20) },
        { key: 'd', uses: cleaner(30) },
        { key: 'p' },
    ]);

    it('f027 AS1-3 is one for all, or one each', () => {
        render(
            <Uses
                variants={VARIANTS}
                start={draftUses(
                    VARIANTS.map(({ key }) => ({ key, uses: cleaner(20) })),
                )}
            />,
        );
        const same = screen.getByRole('switch', { name: /Same for all/ });
        expect(same.getAttribute('aria-checked')).toBe('true');
        expect(screen.getAllByRole('textbox')).toHaveLength(1);

        fireEvent.click(same);
        type('Amount of Shoe Cleaner for Deep, in ml', '30');
        type('Amount of Shoe Cleaner for Premium, in ml', '0');
        expect(screen.getByText('Not used')).toBeTruthy();
        expect(sentUses(now.uses, VARIANTS)).toEqual([
            { item_id: 'Shoe Cleaner', amounts: [20, 30, 0] },
        ]);

        fireEvent.click(same);
        expect(sentUses(now.uses, VARIANTS)).toEqual([
            { item_id: 'Shoe Cleaner', amount: 20 },
        ]);
    });

    it('f027 AS1-3 opens with what each uses, and an empty one is nothing', () => {
        render(<Uses variants={VARIANTS} start={DIFFERENT} />);
        expect(
            screen
                .getAllByRole<HTMLInputElement>('textbox')
                .map((i) => i.value),
        ).toEqual(['20', '30', '0']);
        type(/for Deep/, '');
        expect(sentUses(now.uses, VARIANTS)[0].amounts).toEqual([20, null, 0]);
    });

    it('f027 AS1-3 marks the variant that was refused, or all of them', () => {
        const invalid = () =>
            screen
                .getAllByRole('textbox')
                .map((i) => i.getAttribute('aria-invalid') === 'true');
        const { unmount } = render(
            <Uses
                variants={VARIANTS}
                start={DIFFERENT}
                errors={{ 'uses.0.amounts.2': 'Type a whole number.' }}
            />,
        );
        expect(invalid()).toEqual([false, false, true]);
        expect(screen.getByText('Type a whole number.')).toBeTruthy();
        unmount();

        render(
            <Uses
                variants={VARIANTS}
                start={DIFFERENT}
                errors={{ 'uses.0.amounts': 'At least one.' }}
            />,
        );
        expect(invalid()).toEqual([true, true, true]);
    });
});

const linesOf = (element: React.ReactElement) =>
    [...render(element).container.querySelectorAll('p')].map(
        (p) => p.textContent,
    );

describe('f027 AS1-4 what an item uses, on Prices', () => {
    it('f027 AS1-4 has a line for each product', () => {
        expect(
            linesOf(
                <UsesLines rows={[{ ...WASH, ...usesAriel }]} items={[]} />,
            ),
        ).toEqual(['Uses 1 sachet Ariel']);
    });

    it('f027 AS1-4 says the amounts of the variants where they differ', () => {
        const row = (name: string, cleaner: number, spray: number) => ({
            name,
            uses: [
                {
                    item_id: 'c',
                    name: 'Shoe Cleaner',
                    unit: 'ml',
                    amount: cleaner,
                },
                { item_id: 's', name: 'Spray', unit: 'ml', amount: spray },
            ].filter(({ amount }) => amount > 0),
        });
        expect(
            linesOf(
                <UsesLines
                    rows={[
                        row('Basic', 20, 5),
                        row('Deep', 30, 5),
                        row('Quick', 0, 5),
                    ]}
                    items={[]}
                />,
            ),
        ).toEqual([
            'Uses Shoe Cleaner: 20 ml Basic, 30 ml Deep',
            'Uses 5 ml Spray',
        ]);
    });
});

const userOf = (name: string, amount = 1, family: UsedBy['family'] = null) => ({
    item_id: name,
    name,
    amount,
    family,
});
const SHOES = { id: 'shoes', name: 'Shoe Cleaning' };
const SHOE_USERS = [
    userOf('Shoe Cleaning, Basic', 20, SHOES),
    userOf('Shoe Cleaning, Deep', 30, SHOES),
];

describe('f027 AS1-6 retiring a product that is used', () => {
    const says = (used_by: UsedBy[], sold?: 'not_sold') =>
        render(<RetireText item={{ sold, used_by }} />).container.textContent;

    it('f027 AS1-6 names the services first', () => {
        expect(says([userOf('Wash'), userOf('Hot wash')])).toMatch(
            /^Wash and Hot wash use it\. They will use it no more\.The counter stops/,
        );
        expect(says([userOf('Wash')], 'not_sold')).toBe(
            'Wash uses it. It will use it no more.You can put it back on the list later.',
        );
        expect(says([])).toMatch(/^The counter stops offering it\./);
    });

    it('f027 AS1-6 names an item with variants once', () => {
        expect(says(SHOE_USERS)).toMatch(
            /^Shoe Cleaning uses it\. It will use it no more\./,
        );
    });
});

describe('f027 AS1-7 the services that use a product', () => {
    it('f027 AS1-7 are named with their amounts', () => {
        render(
            <UsedByList
                id="item"
                items={ITEMS}
                product={{
                    ...ARIEL,
                    used_by: [userOf('Wash', 2)],
                }}
            />,
        );
        const users = within(screen.getByRole('region', { name: 'Used by' }));
        expect(users.getByRole('listitem').textContent).toBe('Wash2 sachet');
        expect(document.querySelector('[data-picture=washer]')).toBeTruthy();
    });

    it('f027 AS1-7 an item with variants is there once, with the amount of each', () => {
        render(
            <UsedByList
                id="item"
                items={[
                    ...ITEMS,
                    item({
                        id: 'Shoe Cleaning, Basic',
                        // Not a service, which is the plain picture.
                        kind: 'dryer',
                    }),
                ]}
                product={{
                    ...ARIEL,
                    unit: 'ml',
                    used_by: [SHOE_USERS[0], userOf('Wash', 5), SHOE_USERS[1]],
                }}
            />,
        );
        expect(
            screen.getAllByRole('listitem').map((row) => row.textContent),
        ).toEqual(['Shoe Cleaning20 ml Basic, 30 ml Deep', 'Wash5 ml']);
        expect(document.querySelector('[data-picture=dryer]')).toBeTruthy();
    });

    it('f027 AS1-7 a variant of two options has both names', () => {
        render(
            <UsedByList
                id="item"
                items={[]}
                product={{
                    ...ARIEL,
                    unit: 'ml',
                    used_by: [
                        userOf('Shoe Cleaning, Basic, White', 20, SHOES),
                        userOf('Shoe Cleaning, Deep, White', 30, SHOES),
                    ],
                }}
            />,
        );
        expect(
            screen.getByText('20 ml Basic White, 30 ml Deep White'),
        ).toBeTruthy();
    });

    it('f027 AS1-7 or it says that nothing uses it yet', () => {
        render(<UsedByList id="item" items={ITEMS} product={ARIEL} />);
        expect(screen.getByText(/^Nothing uses it yet\./)).toBeTruthy();
    });
});

describe('f027 AS3-5 under a product that is not sold', () => {
    it('f027 AS3-5 is how many services use it', () => {
        expect(
            [
                [],
                [userOf('Wash')],
                [userOf('Wash'), userOf('Dry'), userOf('Hot wash')],
            ].map(usersText),
        ).toEqual([
            'Nothing uses it yet',
            'Used by 1 service',
            'Used by 3 services',
        ]);
    });

    it('f027 AS3-5 counts an item with variants once', () => {
        expect(usersText(SHOE_USERS)).toBe('Used by 1 service');
        expect(usersText([...SHOE_USERS, userOf('Wash')])).toBe(
            'Used by 2 services',
        );
    });
});

const WASHES = { ...WASH, ...usesAriel };
const PARTS: PackagePart[] = [
    { name: null, quantity: 1, items: ['Wash'], usual: 'Wash' },
    {
        name: 'Detergent',
        quantity: 1,
        items: ['Ariel', 'Soak'],
        usual: 'Ariel',
    },
];
const SOAK = item({ id: 'Soak', name: 'Soak', kind: 'service', ...usesAriel });
const FULL = item({
    id: 'Full',
    name: 'Full',
    kind: 'package',
    parts: PARTS,
});

describe('f027 AS4-1 what a package uses', () => {
    function Package({ onChange }: { onChange: (to: LeftOut[]) => void }) {
        const [leftOut, setLeftOut] = useState<LeftOut[]>([]);

        return (
            <PackageUses
                id="item"
                parts={PARTS}
                items={[WASHES, SOAK, ARIEL, FULL]}
                leftOut={leftOut}
                onChange={(to) => {
                    onChange(to);
                    setLeftOut(to);
                }}
            />
        );
    }

    it('f027 AS4-1 is ticked for each part and pick, and can be left out', () => {
        const onChange = vi.fn();
        render(<Package onChange={onChange} />);
        const tick = (part: string) =>
            within(screen.getByRole('group', { name: part })).getByRole(
                'checkbox',
            );
        expect(tick('Wash').getAttribute('aria-checked')).toBe('true');
        expect(
            tick('Soak, when picked as detergent').getAttribute('aria-checked'),
        ).toBe('true');

        fireEvent.click(tick('Wash'));
        expect(onChange).toHaveBeenLastCalledWith([
            { part: 'Wash', item_id: 'Ariel' },
        ]);
        expect(
            screen.getByRole('checkbox', { name: 'Ariel Left out' }),
        ).toBeTruthy();
        expect(
            screen.getByRole('checkbox', { name: 'Ariel 1 sachet' }),
        ).toBeTruthy();

        fireEvent.click(tick('Wash'));
        expect(onChange).toHaveBeenLastCalledWith([]);
    });

    it('f027 AS4-1 says when nothing in it uses a product', () => {
        render(
            <PackageUses
                id="item"
                parts={PARTS}
                items={[WASH, ARIEL]}
                leftOut={[]}
                onChange={() => {}}
            />,
        );
        expect(screen.getByText('Nothing in it uses a product.')).toBeTruthy();
    });

    it('f027 AS4-1 does not send what is left out of a part that is gone', () => {
        const leftOut = [
            { part: 'Wash', item_id: 'Ariel' },
            { part: 'Dry', item_id: 'Ariel' },
        ];
        expect(sentLeftOut(leftOut, PARTS)).toEqual([leftOut[0]]);
    });
});

describe('f027 AS4-3 a part that starts to use a product', () => {
    const question = (
        box: Partial<CatalogueItem> = {},
        wash: CatalogueItem = WASH,
        onSubmit = vi.fn(),
        onSaveAndOpen = vi.fn(),
    ) =>
        render(
            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    onSubmit();
                }}
            >
                <LeaveOutThere
                    rows={[wash]}
                    uses={draftUses([{ key: 'w', ...usesAriel }])}
                    items={[wash, ARIEL, { ...FULL, ...box }]}
                    onSaveAndOpen={onSaveAndOpen}
                />
            </form>,
        ).container.textContent;

    it('f027 AS4-3 names the package, and one button saves and opens it', () => {
        const calls: string[] = [];
        const text = question(
            {},
            WASH,
            vi.fn(() => calls.push('saved')),
            vi.fn((box: CatalogueItem) => calls.push(box.name)),
        );
        expect(text).toContain(
            'Full also has a detergent. Leave Ariel out there?',
        );
        expect(document.querySelector('form [type=submit]')).toBeNull();
        press('Save and open Full');
        expect(calls).toEqual(['Full', 'saved']);
    });

    it('f027 AS4-3 names a product that is always in the package', () => {
        expect(
            question({
                parts: [
                    PARTS[0],
                    {
                        name: null,
                        quantity: 1,
                        items: ['Ariel'],
                        usual: 'Ariel',
                    },
                ],
            }),
        ).toContain('Full also has Ariel. Leave Ariel out there?');
    });

    it('f027 AS4-3 does not ask when there is nothing to decide', () => {
        expect(question({ parts: [PARTS[0]] })).toBe('');
        expect(question({ active: false })).toBe('');
        expect(question({}, WASHES)).toBe('');
        expect(
            question({ left_out: [{ part: 'Wash', item_id: 'Ariel' }] }),
        ).toBe('');
    });
});

describe('f027 AS4-5 what a package leaves out, on Prices', () => {
    it('f027 AS4-5 names the product and the part', () => {
        expect(
            linesOf(
                <UsesLines
                    rows={[
                        {
                            ...FULL,
                            left_out: [{ part: 'Wash', item_id: 'Ariel' }],
                        },
                    ]}
                    items={ITEMS}
                />,
            ),
        ).toEqual(['Leaves out Ariel of Wash']);
    });
});

describe('f027 AS6-1 what a product comes in', () => {
    function Pack({ error }: { error?: string }) {
        const [pack, setPack] = useState(draftPack(null));

        return (
            <PackFields
                id="item"
                pack={pack}
                unit="ml"
                onChange={setPack}
                error={error}
            />
        );
    }

    it('f027 AS6-1 has a name and how many, and says what one is', () => {
        render(<Pack />);
        type('Name', 'jug');
        expect(screen.queryByText(/^1 jug is/)).toBeNull();
        type('How many in one', '4000');
        expect(screen.getByText('1 jug is 4,000 ml')).toBeTruthy();
    });

    it('f027 AS6-1 is nothing when empty, and half of it is refused', () => {
        expect(sentPack({ name: ' ', units: '' })).toBeNull();
        expect(sentPack({ name: ' jug ', units: '4000' })).toEqual({
            name: 'jug',
            units: 4000,
        });
        expect(sentPack({ name: 'jug', units: 'x' })).toEqual({
            name: 'jug',
            units: 0,
        });

        render(<Pack error="Type a name and how many it holds." />);
        expect(field('Name').getAttribute('aria-invalid')).toBe('true');
        expect(
            document.getElementById(
                field('How many in one').getAttribute('aria-describedby')!,
            )?.textContent,
        ).toBe('Type a name and how many it holds.');
    });
});
