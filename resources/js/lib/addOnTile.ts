import type { CountedTile } from '@/components/pick/PickTiles';
import { less, more, MOST_ROWS, tap, tileOf } from '@/lib/addOns';
import type { At, Limits, Refusal } from '@/lib/addOns';
import type { RefusedAddOn } from '@/lib/offers';
import { onHand, tooFew } from '@/lib/unitsLeft';
import type { CounterItem } from '@/types';

/** The tile of an add-on, for one single item or for all, each of which `has` so many (024 R14). */
export function addOnTile(
    addOn: CounterItem,
    has: number[],
    at: At,
    limits: Limits,
    /** With how many each then has. */
    onChange: (has: number[]) => void,
): CountedTile {
    const { on, have } = tileOf(has, at);
    const { says } = tap(has, at, limits);
    const off = says ? why(says, addOn) : undefined;
    const tile = {
        item: addOn,
        picked: on,
        about: [addOn.price.text, ...(off ? [] : onHand(addOn))],
        off,
    };

    if (at === 'all') {
        const some = !on && have > 0;

        return some ? { ...tile, some: `${have} of ${has.length}` } : tile;
    }

    if (!on || addOn.one_only) {
        return tile;
    }

    const next = more(has, at, limits).has;

    return {
        ...tile,
        count: have,
        counter: {
            onLess: () => onChange(less(has, at)),
            onMore: next[at] > have ? () => onChange(next) : undefined,
        },
    };
}

/** One that the variant cannot have (024 AS2-18). */
export const refusedTile = ({ item, values }: RefusedAddOn): CountedTile => ({
    item,
    picked: false,
    about: [item.price.text],
    off: `Not with ${values.join(', ')}`,
});

const why = (says: Refusal, addOn: CounterItem) =>
    says === 'limit' ? `${MOST_ROWS} add-ons is the most` : tooFew(addOn);
