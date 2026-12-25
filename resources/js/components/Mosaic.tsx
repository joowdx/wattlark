import Picture from '@/components/Picture';
import type { PictureProps } from '@/components/Picture';
import { cn } from '@/lib/utils';

/** What a shop sells: washes, dries, products and services. */
export const ONE_OF_EACH: Pick<PictureProps, 'kind'>[] = [
    { kind: 'washer' },
    { kind: 'dryer' },
    { kind: 'product' },
    { kind: 'service' },
];

/** Which picture goes in each square; two or three fill the four by coming round again. */
const SQUARES = [[], [0], [0, 1, 1, 0], [0, 1, 2, 0], [0, 1, 2, 3]];

/** Up to four pictures as one, for what is made of many things: a price list, a shift. */
export default function Mosaic({
    of,
    size,
    className,
}: {
    of: Pick<PictureProps, 'kind' | 'icon' | 'colour'>[];
    size?: number;
    className?: string;
}) {
    const squares = SQUARES[Math.min(of.length, 4)];

    return (
        <div
            aria-hidden="true"
            style={size === undefined ? undefined : { width: size }}
            className={cn(
                'grid aspect-square shrink-0 overflow-hidden rounded-md bg-accent',
                squares.length > 1 && 'grid-cols-2',
                size === undefined && 'w-full',
                className,
            )}
        >
            {squares.map((picture, i) => (
                <Picture key={i} {...of[picture]} className="rounded-none" />
            ))}
        </div>
    );
}
