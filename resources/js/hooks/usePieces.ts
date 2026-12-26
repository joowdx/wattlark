import { useState } from 'react';
import { NOTHING, photosSent, refusedPhoto } from '@/lib/linePhotos';
import type { Piece, Taken } from '@/lib/linePhotos';

/** What was taken for the single items of a sale, also of those that were removed and may come back. */
export function usePieces() {
    const [taken, setTaken] = useState<Partial<Record<string, Taken>>>({});

    /** Changes what is taken for a single item, by then: a photo comes back while others are typed. */
    const change = (key: string, to: (taken: Taken) => Taken) =>
        setTaken((now) => ({ ...now, [key]: to(now[key] ?? NOTHING) }));

    return {
        /** The single items of an item that is `each` times in each of the units. */
        piecesOf: (item: string, units: number[], each: number): Piece[] =>
            units.flatMap((unit) =>
                Array.from({ length: each }, (_, i) => {
                    const key = `${item}:${unit}:${i}`;

                    return { key, taken: taken[key] ?? NOTHING };
                }),
            ),
        change,
        /** Marks the photos with something said about them, by their place among those sent. */
        refuse: (pieces: Piece[], said: (at: number) => string | undefined) =>
            photosSent(pieces).forEach(({ key, sha256 }, at) => {
                const why = said(at);

                if (why) {
                    change(key, (now) => refusedPhoto(now, sha256, why));
                }
            }),
    };
}
