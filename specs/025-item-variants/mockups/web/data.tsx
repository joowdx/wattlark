import { default as Picture } from '@/components/Picture';
import { moneyText } from '@/lib/money';
import type { ItemKind } from '@/types';

/** One combination of values. `on` is whether it is sold; a price of null was never typed. */
export type Variant = { values: string[]; on: boolean; price: number | null; onHand: number; low: number | null };
export type Option = { name: string; values: string[] };
export type Offer = { id: string; notFor: string[] };
export type Thing = {
    id: string;
    name: string;
    kind: ItemKind;
    price: number;
    unit?: string;
    icon?: string;
    colour?: number;
    onHand?: number;
    low?: number;
    /** It was sold, so turning on Variants asks which one it was. */
    sold?: boolean;
    options?: Option[];
    variants?: Variant[];
    addOns?: Offer[];
    addOnOnly?: boolean;
};

const v = (values: string, price: number | null, onHand = 0, low: number | null = null): Variant => ({ values: values.split('/'), on: price !== null, price, onHand, low });
const extra = { kind: 'service', addOnOnly: true } as const;

export const START: Thing[] = [
    { id: 'wash', name: 'Wash', kind: 'washer', price: 7000 },
    { id: 'dry', name: 'Dry', kind: 'dryer', price: 7000 },
    {
        id: 'shoes', name: 'Shoe Cleaning', kind: 'service', price: 19900, icon: 'shoe', colour: 9, sold: true,
        options: [{ name: 'Type', values: ['Basic', 'Deep', 'Premium'] }, { name: 'Colour', values: ['Colored', 'White'] }],
        variants: [v('Basic/Colored', 19900), v('Basic/White', 24900), v('Deep/Colored', 29900), v('Deep/White', 34900), v('Premium/Colored', 39900), v('Premium/White', 44900)],
        addOns: [{ id: 'repel', notFor: ['Premium'] }, { id: 'reglue', notFor: [] }, { id: 'rush', notFor: [] }],
    },
    { id: 'spray', name: 'Linen Spray', kind: 'product', price: 12000, unit: 'bottle', icon: 'detergent', colour: 0, sold: true, options: [{ name: 'Size', values: ['100 ml', '200 ml', '500 ml'] }], variants: [v('100 ml', 12000, 8, 3), v('200 ml', 20000, 3, 4), v('500 ml', 38000, 0, 2)] },
    {
        id: 'wire', name: 'Wire', kind: 'product', price: 4500, unit: 'roll', icon: 'hanger', colour: 5, sold: true,
        options: [{ name: 'Colour', values: ['Red', 'Black'] }, { name: 'Length', values: ['5 m', '10 m'] }],
        variants: [v('Red/5 m', 4500, 6, 2), v('Red/10 m', null), v('Black/5 m', 4500, 9, 2), v('Black/10 m', 8000, 4, 2)],
    },
    { id: 'bag', name: 'Laundry Bag', kind: 'product', price: 6000, unit: 'piece', icon: 'bag', colour: 4, onHand: 14, low: 5, sold: true },
    { id: 'fold', name: 'Folding', kind: 'service', price: 3000, icon: 'folded', colour: 12, sold: true },
    { id: 'ariel', name: 'Ariel', kind: 'product', price: 1200, unit: 'sachet', icon: 'sachet', colour: 9, onHand: 34, low: 10, sold: true },
    { id: 'downy', name: 'Downy', kind: 'product', price: 1000, unit: 'sachet', icon: 'conditioner', colour: 2, onHand: 21, low: 10, sold: true },
    { id: 'repel', name: 'Water Repellent', price: 12000, icon: 'stain', colour: 7, ...extra },
    { id: 'reglue', name: 'Partial Reglue', price: 15000, icon: 'shoe', colour: 8, ...extra },
    { id: 'rush', name: 'Rush Service', price: 9900, icon: 'delivery', colour: 5, ...extra },
];

export const pesos = (minor: number) => moneyText(minor, 'PHP');
export const fullName = (t: Thing, values: string[] = []) => [t.name, ...values].join(', ');
export const isLow = (onHand: number, low?: number | null) => low !== null && low !== undefined && onHand <= low;

/** The lowest and the highest price of what is on sale, or the one price. */
export function priceRange(t: Thing): string {
    const prices = (t.variants ?? []).filter((x) => x.on).map((x) => x.price!);

    if (!prices.length) {
        return pesos(t.price);
    }

    const [least, most] = [Math.min(...prices), Math.max(...prices)];

    return least === most ? pesos(least) : `${pesos(least)} to ${pesos(most)}`;
}

/** Every combination, with the last option changing first. */
export const combinations = <T,>(lists: T[][]): T[][] => lists.reduce<T[][]>((all, list) => all.flatMap((c) => list.map((x) => [...c, x])), [[]]);

/** What a place under Item, Product or the search stands for: a thing without variants, or one of them. */
export type Sellable = { thing: Thing; values: string[]; price: number; onHand?: number; low?: number | null };
export const sellables = (things: Thing[]): Sellable[] =>
    things.flatMap((thing): Sellable[] =>
        thing.variants
            ? thing.variants.filter((x) => x.on).map((x) => ({ thing, values: x.values, price: x.price!, onHand: thing.kind === 'product' ? x.onHand : undefined, low: x.low }))
            : [{ thing, values: [], price: thing.price, onHand: thing.onHand, low: thing.low }],
    );

export const ThingPicture = ({ of, size, dimmed, className }: { of: Thing; size?: number; dimmed?: boolean; className?: string }) => <Picture kind={of.kind} icon={of.icon} colour={of.colour} size={size} dimmed={dimmed} className={className} />;
