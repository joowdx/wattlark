import type { ComponentProps } from 'react';
import { Drawing } from '@/components/ItemPicture';
import type { Piece, Shades } from '@/components/ItemPicture';
import { ground } from '@/components/Picture';

export type PagePicture = Shades & { pieces: Piece[] };

/** What stands for a page; its name is beside it, so a screen reader is not told. */
export default function StillPicture({
    of: { pieces, ...shades },
    ...props
}: { of: PagePicture } & ComponentProps<'div'>) {
    return (
        <div
            aria-hidden="true"
            style={ground(shades)}
            className="relative aspect-square w-full overflow-hidden rounded-md"
            {...props}
        >
            <Drawing shades={shades} pieces={pieces} />
        </div>
    );
}
