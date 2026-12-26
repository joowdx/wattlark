import {
    ITEMS as DRAWN,
    ThingPicture,
    pesos,
    priceRange,
} from '../../../024-add-ons/mockups/web/data';
import type { Thing as Sellable } from '../../../024-add-ons/mockups/web/data';

export { ThingPicture, pesos, priceRange };
export type Sold = 'own' | 'add_on' | 'choice' | 'not_sold';
/** What an item takes of a product: one amount, or one for each variant (0 is not used). */
export type Use = { id: string; amount: number; each?: Record<string, number> };
export type Pack = { name: string; units: number };
/** Something that a part or a pick uses, but not in this package. */
export type LeftOut = { item: string; product: string };
export type Thing = Sellable & {
    sold?: Sold;
    unit?: string;
    low?: number;
    pack?: Pack;
    counted?: string;
    uses?: Use[];
    leftOut?: LeftOut[];
    retired?: boolean;
};

const shopOnly = {
    kind: 'product',
    price: 0,
    unit: 'ml',
    sold: 'not_sold',
} as const;
export const ITEMS: Thing[] = [
    {
        id: 'wash',
        name: 'Wash',
        kind: 'washer',
        price: 7000,
        uses: [{ id: 'ariel', amount: 1 }],
    },
    {
        id: 'hot',
        name: 'Hot wash',
        kind: 'washer',
        price: 9000,
        uses: [{ id: 'ariel', amount: 2 }],
    },
    { id: 'dry', name: 'Dry', kind: 'dryer', price: 7000 },
    {
        id: 'full',
        name: 'Full',
        kind: 'package',
        price: 18000,
        colour: 7,
        parts: [
            { name: null, items: ['wash'] },
            { name: null, items: ['dry'] },
            { name: 'Detergent', items: ['ariel', 'surf', 'tide'] },
            { name: 'Softener', items: ['downy', 'del'] },
        ],
        leftOut: [{ item: 'wash', product: 'ariel' }],
    },
    {
        id: 'sneaker',
        name: 'Sneaker Day',
        kind: 'package',
        price: 39900,
        colour: 5,
        parts: [
            { name: null, items: ['hot'] },
            { name: null, items: ['dry'] },
            { name: 'Extra', items: ['repel', 'fold'] },
        ],
    },
    {
        id: 'shoes',
        name: 'Shoe Cleaning',
        kind: 'service',
        price: 19900,
        icon: 'shoe',
        colour: 9,
        options: [['Type', ['Basic', 'Deep', 'Premium']]],
        variants: {
            Basic: { price: 19900 },
            Deep: { price: 29900 },
            Premium: { price: 39900 },
        },
        addOns: [{ id: 'repel', notFor: ['Premium'] }],
        uses: [
            {
                id: 'cleaner',
                amount: 20,
                each: { Basic: 20, Deep: 30, Premium: 40 },
            },
            {
                id: 'repellent',
                amount: 15,
                each: { Basic: 0, Deep: 0, Premium: 15 },
            },
        ],
    },
    {
        id: 'fold',
        name: 'Folding',
        kind: 'service',
        price: 3000,
        icon: 'folded',
        colour: 12,
    },
    {
        id: 'repel',
        name: 'Water Repellent',
        kind: 'service',
        price: 12000,
        icon: 'stain',
        colour: 7,
        addOnOnly: true,
        oneOnly: true,
        sold: 'add_on',
        uses: [{ id: 'repellent', amount: 15 }],
    },
    {
        id: 'ariel',
        name: 'Ariel',
        kind: 'product',
        price: 1200,
        unit: 'sachet',
        icon: 'sachet',
        colour: 9,
        onHand: 1,
        low: 10,
        counted: 'Dec 20, 8:05 PM',
    },
    {
        id: 'surf',
        name: 'Surf',
        kind: 'product',
        price: 1000,
        unit: 'sachet',
        icon: 'sachet',
        colour: 1,
        onHand: 42,
        low: 10,
        pack: { name: 'box', units: 36 },
        counted: 'Dec 20, 8:05 PM',
    },
    {
        id: 'tide',
        name: 'Tide',
        kind: 'product',
        price: 1500,
        unit: 'sachet',
        icon: 'powder',
        colour: 3,
        onHand: 0,
        low: 5,
        counted: 'Dec 20, 8:06 PM',
    },
    {
        id: 'downy',
        name: 'Downy',
        kind: 'product',
        price: 1000,
        unit: 'sachet',
        icon: 'conditioner',
        colour: 2,
        onHand: 21,
        low: 10,
        counted: 'Dec 20, 8:06 PM',
    },
    {
        id: 'del',
        name: 'Del',
        kind: 'product',
        price: 900,
        unit: 'sachet',
        icon: 'conditioner',
        colour: 6,
        onHand: 18,
        low: 10,
        counted: 'Dec 20, 8:07 PM',
    },
    {
        id: 'cleaner',
        name: 'Shoe Cleaner',
        icon: 'soap',
        colour: 9,
        onHand: 5500,
        low: 1000,
        pack: { name: 'jug', units: 4000 },
        counted: 'Today, 9:30 AM',
        ...shopOnly,
    },
    {
        id: 'repellent',
        name: 'Repellent Spray',
        icon: 'stain',
        colour: 0,
        onHand: -30,
        low: 100,
        pack: { name: 'can', units: 500 },
        counted: 'Dec 13, 8:02 PM',
        ...shopOnly,
    },
    {
        id: 'bleach',
        name: 'Bleach',
        icon: 'bleach',
        colour: 10,
        onHand: 900,
        ...shopOnly,
    },
];
// What is picked in is 024's own drawing, and it reads this list.
DRAWN.splice(0, DRAWN.length, ...ITEMS);

export const thing = (id: string) => ITEMS.find((t) => t.id === id)!;
export const soldAs = (t: Thing): Sold => t.sold ?? 'own';
export const isSold = (t: Thing) => soldAs(t) !== 'not_sold';
export const products = () => ITEMS.filter((t) => t.kind === 'product');
/** Stands in for the server: what a form saves, the other pages show. */
export const save = (id: string, change: Partial<Thing>) => {
    Object.assign(thing(id), change);
    Object.assign(
        DRAWN.find((t) => t.id === id)!,
        change,
    );
};

export const number = (n: number) =>
    `${n < 0 ? '−' : ''}${Math.abs(n).toLocaleString('en')}`;
export const units = (n: number, of: Thing) => `${number(n)} ${of.unit}`;
export const plural = (name: string, n = 2) =>
    n === 1 ? name : /(x|s|ch|sh)$/.test(name) ? `${name}es` : `${name}s`;
export const listed = new Intl.ListFormat('en', { type: 'conjunction' });
/** `1 jug and 1,500 ml`, once there is a whole pack. */
export const inPacks = (n: number, of: Thing) => {
    if (!of.pack || n < of.pack.units) {
        return undefined;
    }

    const packs = Math.floor(n / of.pack.units);
    const rest = n % of.pack.units;

    return listed.format([
        `${number(packs)} ${plural(of.pack.name, packs)}`,
        ...(rest ? [units(rest, of)] : []),
    ]);
};

/** `20 ml Basic, 30 ml Deep`, or `1 sachet`. */
export const amountText = ({ id, amount, each }: Use) => {
    const product = thing(id);

    return each
        ? Object.entries(each)
              .filter(([, n]) => n > 0)
              .map(([variant, n]) => `${units(n, product)} ${variant}`)
              .join(', ')
        : units(amount, product);
};
export const usersOf = (id: string) =>
    ITEMS.flatMap((t) =>
        (t.uses ?? [])
            .filter((u) => u.id === id)
            .map((use) => ({ item: t, use })),
    );
export const isLeftOut = (of: Thing, item: string, product: string) =>
    !!of.leftOut?.some((o) => o.item === item && o.product === product);
/** The packages in which `id` is a part or a pick. */
export const packagesWith = (id: string) =>
    ITEMS.filter((t) => t.parts?.some((p) => p.items.includes(id)));

/** What one of an item uses, with the value of its variant. */
export const usedBy = (id: string, variant?: string) =>
    (thing(id).uses ?? [])
        .map((u) => ({
            product: u.id,
            by: id,
            units: u.each ? (u.each[variant ?? ''] ?? 0) : u.amount,
        }))
        .filter((u) => u.units > 0);
