import PickTiles from '@/components/pick/PickTiles';
import type { CountedTile } from '@/components/pick/PickTiles';
import { less, more, MOST_ROWS, tap, tileOf } from '@/lib/addOns';
import type { At, Limits, Refusal } from '@/lib/addOns';
import { eachHas } from '@/lib/saleLines';
import type { CounterLine, RefusedAddOn } from '@/lib/saleLines';
import { onHand, tooFew } from '@/lib/unitsLeft';
import type { CounterItem } from '@/types';

/** A tile for each add-on that is offered, for one single item of the line or for all (024 R14). */
export default function AddOnTiles({
    line,
    at,
    limits,
    onChange,
}: {
    line: CounterLine;
    at: At;
    limits: (addOn: CounterItem) => Limits;
    /** `has` is how many each single item of the line then has. */
    onChange: (addOn: CounterItem, has: number[]) => void;
}) {
    const tileFor = (addOn: CounterItem): CountedTile => {
        const has = eachHas(line, addOn);
        const { on, have } = tileOf(has, at);
        const { says } = tap(has, at, limits(addOn));
        const off = says ? why(says, addOn) : undefined;
        const tile = {
            item: addOn,
            picked: on,
            about: [addOn.price.text, ...(off ? [] : onHand(addOn))],
            off,
        };

        if (at === 'all') {
            const some = !on && have > 0;

            return some ? { ...tile, some: `${have} of ${line.count}` } : tile;
        }

        if (!on || addOn.one_only) {
            return tile;
        }

        const next = more(has, at, limits(addOn)).has;

        return {
            ...tile,
            count: have,
            counter: {
                onLess: () => onChange(addOn, less(has, at)),
                onMore:
                    next[at] > have ? () => onChange(addOn, next) : undefined,
            },
        };
    };

    return (
        <PickTiles
            label="Add-ons"
            several
            tiles={[...line.offered.map(tileFor), ...line.refused.map(refused)]}
            onTap={(id) => {
                const addOn = line.offered.find((o) => o.id === id)!;
                onChange(
                    addOn,
                    tap(eachHas(line, addOn), at, limits(addOn)).has,
                );
            }}
        />
    );
}

/** One that the variant of the line cannot have (024 AS2-18). */
const refused = ({ item, values }: RefusedAddOn): CountedTile => ({
    item,
    picked: false,
    about: [item.price.text],
    off: `Not with ${values.join(', ')}`,
});

const why = (says: Refusal, addOn: CounterItem) =>
    says === 'limit' ? `${MOST_ROWS} add-ons is the most` : tooFew(addOn);
