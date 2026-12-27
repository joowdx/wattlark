import type { TakenAddOn } from '@/lib/addOns';
import { strictest } from '@/lib/asks';
import { isChoice, times } from '@/lib/packages';
import { namedPieces } from '@/lib/saleLines';
import { valueNames } from '@/lib/families';
import type { RefusedAddOn } from '@/lib/offers';
import type { CounterLine } from '@/lib/saleLines';
import type { CounterItem } from '@/types';

// Photos go when nothing asks for them any more, and add-ons when another variant is not offered them;
// both only after a question (024 AS4-4, AS2-19, FR-017).

/** What a change takes away: the keys of the single items that lose their photos, and the question before it. */
export type Erasing = { title: string; keys: string[]; text: string };

type Named = ReturnType<typeof namedPieces>[number];

function erasing(
    pieces: Named[],
    item: CounterItem | undefined,
): Erasing | null {
    const gone = pieces.filter(
        ({ asks, taken }) => asks !== 'no' && taken.photos.length > 0,
    );
    const photos = gone.reduce((n, { taken }) => n + taken.photos.length, 0);

    if (photos === 0) {
        return null;
    }

    const names =
        gone.length > 3
            ? times(gone.length, item?.name ?? '')
            : gone.map(({ name }) => name).join(' and ');

    return {
        title: 'Erase photos?',
        keys: gone.map(({ key }) => key),
        text: `The ${photos === 1 ? 'photo' : 'photos'} of ${names} will be erased.`,
    };
}

/** When `pick` takes the place of what is picked in the choice at `at`. */
export function erasedByPick(
    line: CounterLine,
    at: number,
    pick: CounterItem | undefined,
): Erasing | null {
    const parts = line.item?.parts ?? [];
    const part = parts.indexOf(parts.filter(isChoice)[at]);
    const asker = line.askers.find((a) => a.part === part);

    return pick && pick.asks_photo !== 'no'
        ? null
        : erasing(
              namedPieces(line).filter((p) => p.part === part),
              asker?.item,
          );
}

/** When each single item of the line `has` that many of `addOn`. */
export function erasedByAddOn(
    line: CounterLine,
    addOn: CounterItem,
    has: number[],
): Erasing | null {
    return erasedOwn(
        line,
        line.item,
        ({ piece, item }) => item.id !== addOn.id || has[piece - 1] > 0,
    );
}

/** The add-ons of the line that `variant` is not offered. */
export function comingOff(
    line: CounterLine,
    variant: CounterItem,
): RefusedAddOn[] {
    const taken = [...new Set(line.addOns.map(({ item }) => item))];

    return taken.flatMap((item) => {
        const offer = variant.add_ons?.find(({ id }) => id === item.id);

        if (offer?.not_for.length === 0) {
            return [];
        }

        const values = valueNames(
            line.family,
            offer?.not_for ?? variant.values,
        );

        return [{ item, values }];
    });
}

/** When `variant` takes the place of the one that the line sells. */
export function erasedByVariant(
    line: CounterLine,
    variant: CounterItem,
): Erasing | null {
    const off = comingOff(line, variant);
    const photos = erasedOwn(
        line,
        variant,
        (taken) => !off.some(({ item }) => item.id === taken.item.id),
    );

    if (off.length === 0) {
        return photos;
    }

    const said = off.map(
        ({ item, values }) =>
            `${item.name} is not offered with ${values.join(', ')} and comes off.`,
    );

    return {
        title: off.length > 1 ? 'Take off add-ons?' : 'Take off an add-on?',
        keys: photos?.keys ?? [],
        text: [...said, ...(photos ? [photos.text] : [])].join(' '),
    };
}

/** The photos of what the line itself sells, once that is `item` and only those add-ons stay. */
function erasedOwn(
    line: CounterLine,
    item: CounterItem | undefined,
    stays: (taken: TakenAddOn) => boolean,
): Erasing | null {
    const asksStill = (at: number) =>
        strictest([
            item?.asks_photo ?? 'no',
            ...line.addOns
                .filter((taken) => taken.piece === at + 1 && stays(taken))
                .map(({ item }) => item.asks_photo),
        ]);

    return erasing(
        namedPieces(line).filter(
            ({ part, at }) => part === null && asksStill(at) === 'no',
        ),
        line.item,
    );
}
