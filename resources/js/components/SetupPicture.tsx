import { Drawing } from '@/components/ItemPicture';
import type { Piece, Shades } from '@/components/ItemPicture';
import { ground } from '@/components/Picture';
import type { SetupPage } from '@/lib/setup';
import pictures from '@/lib/setup-pictures.json';

const PICTURES = pictures as Record<SetupPage, Shades & { pieces: Piece[] }>;

/** What stands for a page of Setup; its name is beside it, so a screen reader is not told. */
export default function SetupPicture({ page }: { page: SetupPage }) {
    const { pieces, ...shades } = PICTURES[page];

    return (
        <div
            aria-hidden="true"
            data-setup-picture={page}
            style={ground(shades)}
            className="relative aspect-square w-full overflow-hidden rounded-md"
        >
            <Drawing shades={shades} pieces={pieces} />
        </div>
    );
}
