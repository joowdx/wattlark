import { Minus, Plus } from 'lucide-react';
import type { KeyboardEvent } from 'react';
import PickTile from '@/components/pick/PickTile';
import type { Tile } from '@/components/pick/PickTile';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';

/** Pictures of one size, so that a wider window has more of them; never fewer than three in a row. */
const TILES =
    'grid w-full grid-cols-[repeat(auto-fill,6.75rem)] items-start gap-x-4 gap-y-5 max-[420px]:grid-cols-3';
const TILE =
    'h-auto w-full min-w-0 flex-col items-stretch justify-start gap-0 rounded-md p-0 text-left font-normal whitespace-normal hover:bg-transparent hover:text-foreground disabled:opacity-100 data-[state=on]:bg-transparent';

/** A tile, and what one less and one more of it do where it can be more than one. */
export type CountedTile = Tile & {
    counter?: {
        onLess: () => void;
        /** Missing when there can be no more of it. */
        onMore?: () => void;
    };
};

/** What there is to pick from (024 US7): one of them, or any number of them. */
export default function PickTiles({
    label,
    several = false,
    tiles,
    onTap,
}: {
    label: string;
    several?: boolean;
    tiles: CountedTile[];
    onTap: (id: string) => void;
}) {
    const picked = tiles
        .filter((t) => t.picked || t.had)
        .map(({ item }) => item.id);
    const drawn = tiles.map(({ counter, ...tile }) => (
        <div key={tile.item.id} data-tile className="relative">
            <ToggleGroupItem
                value={tile.item.id}
                disabled={tile.off !== undefined || tile.had === 'once'}
                className={TILE}
                onKeyDown={(e) => counted(e, counter)}
            >
                <PickTile {...tile} />
            </ToggleGroupItem>
            {counter && <Counter {...tile} {...counter} />}
        </div>
    ));

    return several ? (
        <ToggleGroup
            type="multiple"
            spacing={4}
            aria-label={label}
            value={picked}
            onValueChange={(now) => {
                // Only the one that was tapped is in one of the two.
                const tapped =
                    now.find((id) => !picked.includes(id)) ??
                    picked.find((id) => !now.includes(id));

                if (tapped !== undefined) {
                    onTap(tapped);
                }
            }}
            className={TILES}
        >
            {drawn}
        </ToggleGroup>
    ) : (
        <ToggleGroup
            type="single"
            spacing={4}
            aria-label={label}
            value={picked[0] ?? ''}
            onValueChange={(id) => onTap(id || picked[0])}
            className={TILES}
        >
            {drawn}
        </ToggleGroup>
    );
}

/** `+` and `−` on the keyboard, on a tile that counts. */
function counted(e: KeyboardEvent, counter: CountedTile['counter']) {
    const change =
        e.key === '+' || e.key === '='
            ? counter?.onMore
            : e.key === '-'
              ? counter?.onLess
              : undefined;

    if (change) {
        e.preventDefault();
        change();
    }
}

/** One less and one more, at the foot of the picture. */
function Counter({
    item: { name },
    count = 0,
    onLess,
    onMore,
}: Tile & NonNullable<CountedTile['counter']>) {
    return (
        <div className="pointer-events-none absolute inset-x-0 top-0 aspect-square">
            <div className="pointer-events-auto absolute inset-x-0 bottom-0 flex items-center justify-between rounded-b-md bg-background/85">
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    className="min-w-0 shrink rounded-full"
                    aria-label={`One less ${name}`}
                    onClick={(e) => {
                        // The last one takes these buttons away, so the keyboard goes on from the tile.
                        if (count <= 1) {
                            e.currentTarget
                                .closest('[data-tile]')
                                ?.querySelector('button')
                                ?.focus();
                        }

                        onLess();
                    }}
                >
                    <Minus />
                </Button>
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    className="min-w-0 shrink rounded-full"
                    aria-label={`One more ${name}`}
                    disabled={!onMore}
                    onClick={onMore}
                >
                    <Plus />
                </Button>
            </div>
        </div>
    );
}
