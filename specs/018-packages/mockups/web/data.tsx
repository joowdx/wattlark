import type { ReactNode } from 'react';
import { ground, default as Picture } from '@/components/Picture';
import colours from '../../../../resources/pictures/colours.json';
import drawing from '../package-drawing.json';
import { moneyText } from '@/lib/money';
import type { ItemKind } from '@/types';

export type Part = {
    /** The choice's name; null for a fixed item. */
    name: string | null;
    quantity: number;
    items: string[];
    usual: string;
};
export type Thing = {
    id: string;
    name: string;
    kind: ItemKind | 'package';
    price: number;
    icon?: string;
    colour?: number;
    onHand?: number;
    parts?: Part[];
};

export const COLOURS = ['Purple', 'Pink', 'Indigo', 'Yellow', 'Lime', 'Red', 'Magenta', 'Sky', 'Tan', 'Green', 'Gray', 'Olive', 'Teal'];
export const KIND_NAMES: Record<Thing['kind'], string> = {
    package: 'Package',
    washer: 'Washing',
    dryer: 'Drying',
    service: 'Service',
    product: 'Product',
};
export const pesos = (minor: number) => moneyText(minor, 'PHP');

const item = (id: string, name: string, kind: ItemKind, price: number, rest: Partial<Thing> = {}): Thing => ({ id, name, kind, price, ...rest });
export const ITEMS: Thing[] = [
    item('wash', 'Wash', 'washer', 7000),
    item('hot', 'Hot wash', 'washer', 9000),
    item('dry', 'Dry', 'dryer', 7000),
    item('fold', 'Folding', 'service', 3000, { icon: 'folded', colour: 12 }),
    item('ariel', 'Ariel', 'product', 1200, { icon: 'sachet', colour: 9, onHand: 34 }),
    item('surf', 'Surf', 'product', 1000, { icon: 'sachet', colour: 1, onHand: 12 }),
    item('tide', 'Tide', 'product', 1500, { icon: 'powder', colour: 3, onHand: 0 }),
    item('downy', 'Downy', 'product', 1000, { icon: 'conditioner', colour: 2, onHand: 21 }),
];
export const fixed = (id: string, quantity = 1): Part => ({ name: null, quantity, items: [id], usual: id });
const DETERGENT: Part = { name: 'Detergent', quantity: 1, items: ['ariel', 'surf', 'tide'], usual: 'ariel' };
export const PACKAGES: Thing[] = [
    { id: 'full', name: 'Full', kind: 'package', price: 18000, colour: 7, parts: [fixed('wash'), fixed('dry'), fixed('fold'), DETERGENT, fixed('downy')] },
    { id: 'standard', name: 'Standard', kind: 'package', price: 13000, colour: 4, parts: [fixed('wash'), fixed('dry')] },
];

export const thing = (id: string, all: Thing[] = ITEMS) => all.find((t) => t.id === id)!;
export const separately = (parts: Part[]) => parts.reduce((sum, p) => sum + p.quantity * (p.usual ? thing(p.usual).price : 0), 0);
const orList = (names: string[]) => (names.length < 2 ? names.join() : `${names.slice(0, -1).join(', ')} or ${names.at(-1)}`);
/** `1 × Wash, 1 × Detergent (Ariel, Surf or Tide)` */
export const contents = (parts: Part[]) =>
    parts.map((p) => (p.name === null ? `${p.quantity}\u00a0×\u00a0${thing(p.usual).name}` : `${p.quantity}\u00a0×\u00a0${p.name} (${orList(p.items.map((i) => thing(i).name))})`)).join(', ');
/** `Wash, Dry, 2 × Ariel` */
export const short = (parts: { quantity: number; usual: string }[]) => parts.map((p) => `${p.quantity > 1 ? `${p.quantity} × ` : ''}${thing(p.usual).name}`).join(', ');

export function ThingPicture({ of, size, className = '' }: { of: Pick<Thing, 'kind' | 'icon' | 'colour'>; size?: number; className?: string }): ReactNode {
    if (of.kind !== 'package') {
        return <Picture kind={of.kind} icon={of.icon} colour={of.colour} size={size} className={className} />;
    }

    const shades = { ...colours[of.colour ?? 7], white: '#fff' } as Record<string, string>;

    return (
        <div aria-hidden="true" style={{ ...ground(colours[of.colour ?? 7]), ...(size && { width: size }) }} className={`relative aspect-square shrink-0 overflow-hidden rounded-md ${size ? '' : 'w-full'} ${className}`}>
            <svg viewBox="0 0 100 100" className="absolute inset-0 size-full">
                {(drawing.package as { d: string; fill?: string; stroke?: string; width?: number; opacity?: number }[]).map((p, i) => (
                    <path key={i} d={p.d} fill={p.fill ? shades[p.fill] : 'none'} stroke={p.stroke && shades[p.stroke]} strokeWidth={p.width} strokeLinecap="round" strokeLinejoin="round" opacity={p.opacity} />
                ))}
            </svg>
        </div>
    );
}
