import type { TakenAddOn } from '@/lib/addOns';
import { strictest } from '@/lib/asks';
import { isChoice, times } from '@/lib/packages';
import { namedPieces } from '@/lib/saleLines';
import type { CounterLine } from '@/lib/saleLines';
import type { CounterItem } from '@/types';

// Photos go when nothing asks for them any more, and only after a question (024 AS4-4, FR-017).

/** The photos that a change erases: the keys of their single items, and what is asked before it. */
export type Erasing = { keys: string[]; text: string };

type Named = ReturnType<typeof namedPieces>[number];

function erasing(pieces: Named[], item: CounterItem | undefined) {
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
    const stays = (piece: number) => (a: TakenAddOn) =>
        a.piece === piece && (a.item.id !== addOn.id || has[piece - 1] > 0);
    const asksStill = (at: number) =>
        strictest([
            line.item?.asks_photo ?? 'no',
            ...line.addOns
                .filter(stays(at + 1))
                .map(({ item }) => item.asks_photo),
        ]);

    return erasing(
        namedPieces(line).filter(
            ({ part, at }) => part === null && asksStill(at) === 'no',
        ),
        line.item,
    );
}
