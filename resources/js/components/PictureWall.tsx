import Picture from '@/components/Picture';
import type { ItemKind } from '@/types';

const SHOWN: { kind: ItemKind; colour?: number }[] = [
    { kind: 'washer' },
    { kind: 'dryer' },
    { kind: 'product', colour: 0 },
    { kind: 'service' },
    { kind: 'product', colour: 3 },
    { kind: 'product', colour: 7 },
];

/** Four columns in which no picture stands beside or above its like. */
const WALL = Array.from(
    { length: 24 },
    (_, i) => SHOWN[(i * 5 + (i >> 2)) % SHOWN.length],
);

/** The slanted wall of pictures beside the pages without a side panel, fading into the page. */
export default function PictureWall() {
    return (
        <div
            aria-hidden="true"
            data-part="pictures"
            className="relative h-dvh overflow-hidden after:absolute after:inset-0 after:bg-linear-to-r after:from-transparent after:from-40% after:to-card min-[821px]:sticky min-[821px]:top-0 phone:h-[34vh] phone:after:bg-linear-to-b phone:after:from-30%"
        >
            <div className="grid scale-135 -rotate-12 grid-cols-4 gap-4.5">
                {WALL.map((picture, i) => (
                    <Picture key={i} {...picture} />
                ))}
            </div>
        </div>
    );
}
