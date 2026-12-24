import Picture from '@/components/Picture';
import type { PictureProps } from '@/components/Picture';
import { cn } from '@/lib/utils';

/** Up to four pictures as one, for what is made of many things: a price list, a shift. */
export default function Mosaic({
    of,
    size,
    className,
}: {
    of: Pick<PictureProps, 'kind' | 'colour'>[];
    size?: number;
    className?: string;
}) {
    return (
        <div
            aria-hidden="true"
            style={size === undefined ? undefined : { width: size }}
            className={cn(
                'grid aspect-square shrink-0 grid-cols-2 overflow-hidden rounded-md bg-accent',
                size === undefined && 'w-full',
                className,
            )}
        >
            {of.slice(0, 4).map((picture, i) => (
                <Picture key={i} {...picture} className="rounded-none" />
            ))}
        </div>
    );
}
