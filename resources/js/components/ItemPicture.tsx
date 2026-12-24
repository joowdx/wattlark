import type { ItemKind } from '@/types';
import colours from '../../pictures/colours.json';
import items from '../../pictures/items.json';

// The drawings and colours of services and products (016 data-model.md "The set"). The tablet app
// draws from the same two files, so a picture is the same on both.

export type Shades = { light: string; deep: string };
export type ItemPictureKind = Extract<ItemKind, 'service' | 'product'>;

type Shade = keyof Shades | 'white';
type Piece = {
    d: string;
    fill?: Shade;
    stroke?: Shade;
    width?: number;
    opacity?: number;
    evenOdd?: boolean;
};

const DRAWINGS = items as Record<string, Piece[]>;

/** What an item has until one is chosen, and what an unknown one is drawn as. */
export const PLAIN: Record<ItemPictureKind, { icon: string; colour: number }> =
    {
        service: { icon: 'stars', colour: 12 },
        product: { icon: 'sachet', colour: 0 },
    };

export function itemShades(
    kind: ItemPictureKind,
    colour?: number | null,
): Shades {
    return colours[colour ?? -1] ?? colours[PLAIN[kind].colour];
}

/** The drawing alone, on the ground `Picture` gives it. */
export function ItemDrawing({
    kind,
    icon,
    colour,
}: {
    kind: ItemPictureKind;
    icon?: string | null;
    colour?: number | null;
}) {
    const shades = { ...itemShades(kind, colour), white: '#fff' };
    const pieces = DRAWINGS[icon ?? ''] ?? DRAWINGS[PLAIN[kind].icon];

    return (
        <svg viewBox="0 0 100 100" className="absolute inset-0 size-full">
            {pieces.map(({ d, fill, stroke, width, opacity, evenOdd }, i) => (
                <path
                    key={i}
                    d={d}
                    fill={fill ? shades[fill] : 'none'}
                    stroke={stroke && shades[stroke]}
                    strokeWidth={width}
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    fillRule={evenOdd ? 'evenodd' : undefined}
                    opacity={opacity}
                />
            ))}
        </svg>
    );
}
