import PickTiles from '@/components/pick/PickTiles';
import type { CountedTile } from '@/components/pick/PickTiles';
import {
    eachGets,
    freeFor,
    giveEach,
    hasAlready,
    newWith,
} from '@/lib/addLater';
import type { Extended, Picks } from '@/lib/addLater';
import { tap } from '@/lib/addOns';
import type { At, Limits } from '@/lib/addOns';
import { addOnTile, refusedTile } from '@/lib/addOnTile';
import type { CounterItem } from '@/types';

const HAD = 'Has it already';

/** As `AddOnTiles`, for what an order already has: that is marked and stays as it is (024 AS8-2). */
export default function ExtraTiles({
    of,
    at,
    picks,
    onPick,
}: {
    of: Extended;
    at: At;
    picks: Picks;
    onPick: (picks: Picks) => void;
}) {
    const inShop = of.singles.filter((_, i) => !of.out.includes(i));
    const rows = newWith(of, picks).flatMap(({ taken }) => taken);
    /** Of the single items that can still get it: which of them, and what they get. */
    const still = (addOn: CounterItem) => {
        const places = freeFor(of, addOn);
        const limits: Limits = {
            oneOnly: addOn.one_only === true,
            onHand: addOn.on_hand,
            elsewhere: 0,
            rowsElsewhere: rows.filter(({ item }) => item.id !== addOn.id)
                .length,
        };

        return {
            has: eachGets(of, places, picks, addOn),
            at: at === 'all' ? at : places.indexOf(at),
            limits,
            give: (gets: number[]) =>
                onPick(giveEach(of, places, picks, addOn, gets)),
        };
    };
    const tileFor = (addOn: CounterItem): CountedTile => {
        const { has, at: place, limits, give } = still(addOn);
        const inView = at === 'all' ? inShop : [of.singles[at]];
        const had = inView.every((single) => hasAlready(single, addOn));

        if (has.length === 0 || place === -1) {
            return {
                item: addOn,
                picked: false,
                had: 'once',
                about: [addOn.price.text, HAD],
            };
        }

        const tile = addOnTile(addOn, has, place, limits, give);

        if (had) {
            return {
                ...tile,
                had: 'more',
                about: [addOn.price.text, HAD],
                some: undefined,
            };
        }

        const gets = newWith(of, picks)
            .filter(({ taken }) =>
                taken.some(({ item }) => item.id === addOn.id),
            )
            .map(({ single }) => single);
        const have = inShop.filter(
            (single) => gets.includes(single) || hasAlready(single, addOn),
        ).length;

        return at === 'all' && !tile.picked && have > 0
            ? { ...tile, some: `${have} of ${inShop.length}` }
            : tile;
    };

    return (
        <PickTiles
            label="Add-ons"
            several
            tiles={[...of.offered.map(tileFor), ...of.refused.map(refusedTile)]}
            onTap={(id) => {
                const { has, at, limits, give } = still(
                    of.offered.find((o) => o.id === id)!,
                );
                give(tap(has, at, limits).has);
            }}
        />
    );
}
