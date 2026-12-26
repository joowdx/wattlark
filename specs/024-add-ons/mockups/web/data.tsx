import type { ReactNode } from 'react';
import { ground, default as Picture } from '@/components/Picture';
import { Drawing } from '@/components/ItemPicture';
import { moneyText } from '@/lib/money';
import type { ItemKind } from '@/types';
import colours from '../../../../resources/pictures/colours.json';
import drawings from '../../../../resources/pictures/items.json';

export type Part = { name: string | null; items: string[] };
export type Variant = { price: number; onHand?: number };
/** An add-on of an item, and the values of its variants that it is not offered for. */
export type Offer = { id: string; notFor: string[] };
/** Whether it is sold on its own, only with another item, or only as a pick in a package. */
export type Sold = 'alone' | 'add_on' | 'choice';
export type Thing = {
    id: string;
    name: string;
    kind: ItemKind | 'package';
    price: number;
    icon?: string;
    colour?: number;
    onHand?: number;
    parts?: Part[];
    options?: [name: string, values: string[]][];
    variants?: Record<string, Variant>;
    addOns?: Offer[];
    /** Without it, it is sold on its own. */
    sold?: Sold;
    oneOnly?: boolean;
};

const extra = { kind: 'service', sold: 'add_on', oneOnly: true } as const;
export const ITEMS: Thing[] = [
    { id: 'wash', name: 'Wash', kind: 'washer', price: 7000 },
    { id: 'dry', name: 'Dry', kind: 'dryer', price: 7000 },
    { id: 'full', name: 'Full', kind: 'package', price: 18000, colour: 7, parts: [{ name: null, items: ['wash'] }, { name: null, items: ['dry'] }, { name: 'Detergent', items: ['ariel', 'surf', 'tide'] }, { name: 'Softener', items: ['downy', 'del'] }] },
    {
        id: 'shoes', name: 'Shoe Cleaning', kind: 'service', price: 19900, icon: 'shoe', colour: 9,
        options: [['Type', ['Basic', 'Deep', 'Premium']], ['Colour', ['Colored', 'White']]],
        variants: { 'Basic,Colored': { price: 19900 }, 'Basic,White': { price: 24900 }, 'Deep,Colored': { price: 29900 }, 'Deep,White': { price: 34900 }, 'Premium,Colored': { price: 39900 }, 'Premium,White': { price: 44900 } },
        addOns: [{ id: 'repel', notFor: ['Premium'] }, ...['reglue', 'sole', 'rush', 'laces'].map((id) => ({ id, notFor: [] }))],
    },
    { id: 'spray', name: 'Linen Spray', kind: 'product', price: 12000, icon: 'detergent', colour: 0, options: [['Size', ['100 ml', '200 ml', '500 ml']]], variants: { '100 ml': { price: 12000, onHand: 8 }, '200 ml': { price: 20000, onHand: 3 }, '500 ml': { price: 38000, onHand: 0 } } },
    { id: 'fold', name: 'Folding', kind: 'service', price: 3000, icon: 'folded', colour: 12 },
    { id: 'ariel', name: 'Ariel', kind: 'product', price: 1200, icon: 'sachet', colour: 9, onHand: 34 },
    { id: 'surf', name: 'Surf', kind: 'product', price: 1000, icon: 'sachet', colour: 1, onHand: 12 },
    { id: 'tide', name: 'Tide', kind: 'product', price: 1500, icon: 'powder', colour: 3, onHand: 0 },
    { id: 'downy', name: 'Downy', kind: 'product', price: 1000, icon: 'conditioner', colour: 2, onHand: 21 },
    { id: 'del', name: 'Del', kind: 'product', price: 900, icon: 'conditioner', colour: 6, onHand: 18, sold: 'choice' },
    { id: 'repel', name: 'Water Repellent', price: 12000, icon: 'stain', colour: 7, ...extra },
    { id: 'reglue', name: 'Partial Reglue', price: 15000, icon: 'shoe', colour: 8, ...extra },
    { id: 'sole', name: 'Sole Unyellowing', price: 15000, icon: 'stars', colour: 3, ...extra },
    { id: 'rush', name: 'Rush Service', price: 9900, icon: 'delivery', colour: 5, ...extra },
    { id: 'laces', name: 'Shoelaces', kind: 'product', price: 6000, icon: 'bag', colour: 4, onHand: 14, sold: 'add_on' },
    { id: 'scent', name: 'Deodorizing', price: 8000, icon: 'soap', colour: 12, ...extra },
];

export const thing = (id: string) => ITEMS.find((t) => t.id === id)!;
/** The picked value for which `of` does not offer the add-on. */
export const notWith = (of: Thing, id: string, values: string[]) => of.addOns?.find((o) => o.id === id)?.notFor.find((v) => values.includes(v));
/** Stands in for the server: what Prices saves, the Counter sells. */
export const saveThing = (id: string, { sold, oneOnly, addOns }: { sold: Sold; oneOnly: boolean; addOns: Offer[] }) => {
    Object.assign(thing(id), { sold, oneOnly, addOns: addOns.length ? addOns : undefined });
};
export const offeredBy = (id: string) => ITEMS.filter((t) => t.addOns?.some((o) => o.id === id)).map((t) => t.name);
export const pickedIn = (id: string) => ITEMS.filter((t) => t.parts?.some((p) => p.name && p.items.includes(id))).map((t) => t.name);
export const costOf = (o: Record<string, number>) => Object.entries(o).reduce((sum, [id, n]) => sum + n * thing(id).price, 0);
export const priceWith = (t: Thing, values: string[]) => t.variants?.[values.join()]?.price ?? t.price;
export const pesos = (minor: number) => moneyText(minor, 'PHP');
export const priceRange = (t: Thing) => {
    const prices = Object.values(t.variants ?? {}).map((v) => v.price);

    return prices.length ? `${pesos(Math.min(...prices))} to ${pesos(Math.max(...prices))}` : pesos(t.price);
};

export function ThingPicture({ of, size, className = '' }: { of: Thing; size?: number; className?: string }): ReactNode {
    if (of.kind !== 'package') {
        return <Picture kind={of.kind} icon={of.icon} colour={of.colour} size={size} className={className} />;
    }

    const shades = colours[of.colour ?? 7];

    return (
        <div aria-hidden="true" style={{ ...ground(shades), ...(size && { width: size }) }} className={`relative aspect-square shrink-0 overflow-hidden rounded-md ${size ? '' : 'w-full'} ${className}`}>
            <Drawing shades={shades} pieces={drawings.package as never} />
        </div>
    );
}
