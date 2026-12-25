import type { CSSProperties } from 'react';
import Picture, { ground } from '@/components/Picture';
import SetupPicture from '@/components/SetupPicture';
import type { SetupPage } from '@/lib/setup';

type Tile = { page: SetupPage } | { icon: string; colour: number };

/** Setup's seven pictures twice, between twelve of the drawings an item can have. */
const TILES: Tile[] = [
    { page: 'attendants' },
    { page: 'plugs' },
    { icon: 'iron', colour: 10 },
    { page: 'machines' },
    { page: 'phones' },
    { icon: 'shoe', colour: 8 },
    { icon: 'brush', colour: 4 },
    { page: 'shop' },
    { icon: 'dress', colour: 6 },
    { page: 'payment-methods' },
    { icon: 'toy', colour: 5 },
    { page: 'items' },
    { icon: 'laundry-bag', colour: 8 },
    { page: 'attendants' },
    { page: 'plugs' },
    { icon: 'delivery', colour: 4 },
    { page: 'machines' },
    { page: 'phones' },
    { icon: 'bleach', colour: 10 },
    { icon: 'detergent', colour: 9 },
    { page: 'shop' },
    { icon: 'folded', colour: 9 },
    { page: 'payment-methods' },
    { icon: 'polo', colour: 5 },
    { page: 'items' },
    { icon: 'hanger', colour: 11 },
];

const COLUMNS = 8;
const ROWS = 12;

/** The two machines take four columns and two rows in the middle. */
const isMiddle = (column: number, row: number) =>
    column >= 2 && column < 6 && row >= 5 && row < 7;

/** 21 on for each row: a tile's nearest double is as far off as 26 tiles allow. */
const WALL = Array.from({ length: COLUMNS * ROWS }, (_, i) => ({
    column: i % COLUMNS,
    row: Math.floor(i / COLUMNS),
}))
    .filter(({ column, row }) => !isMiddle(column, row))
    .map((place) => ({
        ...place,
        tile: TILES[(place.column + 21 * place.row) % TILES.length],
    }));

/** From one tile to the next: the least with which the slanted wall covers its panel, whatever
 * the panel's shape. */
const PITCH = 'max(12.3cqw + 2.6cqh, 8.3cqh + 1.8cqw)';

/** Both layers lie on the panel's centre at the same slant, so the machines fill the wall's gap. */
const SLANTED =
    'absolute top-1/2 left-1/2 grid -translate-1/2 -rotate-12 gap-[calc(var(--pitch)*.09)]';

/** The slanted wall of pictures beside the pages without a side panel, fading into the page, with
 * a washer and a dryer at work in its middle. */
export default function PictureWall() {
    return (
        <div
            aria-hidden="true"
            data-part="pictures"
            className="@container-size relative h-dvh overflow-hidden min-[821px]:sticky min-[821px]:top-0 phone:h-[34vh]"
        >
            <div className="absolute inset-0 opacity-60 [mask-image:linear-gradient(to_right,#000_55%,transparent_98%)] phone:[mask-image:linear-gradient(#000_55%,transparent_98%)]">
                <div className={`${SLANTED} grid-cols-8`} style={across(COLUMNS)}>
                    {WALL.map(({ column, row, tile }) => (
                        <div
                            key={`${column}-${row}`}
                            style={{ gridColumn: column + 1, gridRow: row + 1 }}
                        >
                            {'page' in tile ? (
                                <SetupPicture page={tile.page} />
                            ) : (
                                <Picture kind="product" {...tile} />
                            )}
                        </div>
                    ))}
                </div>
            </div>
            <div className={`${SLANTED} grid-cols-2`} style={across(4)}>
                <Running kind="washer" />
                <Running kind="dryer" />
            </div>
        </div>
    );
}

/** As wide as this many of the wall's columns, without the gap after the last. */
function across(columns: number) {
    return {
        '--pitch': PITCH,
        width: `calc(var(--pitch) * ${columns - 0.09})`,
    } as CSSProperties;
}

const GROUNDS = {
    washer: { light: '#3b8bff', deep: '#0b2c70' },
    dryer: { light: '#ff7b42', deep: '#7d2013' },
};

/** A machine at work, upright on its slanted tile so that its water lies level. */
function Running({ kind }: { kind: keyof typeof GROUNDS }) {
    return (
        <div
            style={ground(GROUNDS[kind])}
            className="rounded-xl shadow-[0_1.5rem_4rem_rgba(0,0,0,.6)]"
        >
            <Picture kind={kind} running bare className="rotate-12" />
        </div>
    );
}
