import { dataUrl } from '@/lib/dataUrl';
import { smallerPhotos } from '@/lib/routes';
import type { Asks } from '@/types';

// Photos of what a customer leaves, on each single item of a sale at the Counter (021 US2, research
// R9 and R21).

export const MOST_OF_ONE = 5;

/** The largest file the server takes, and its words for a larger one. */
export type PictureLimit = { bytes: number; message: string };

/** One made smaller by the server, which keeps it for a day under its fingerprint. */
export type Photo = {
    sha256: string;
    /** A `data:` address. */
    url: string;
    /** Why the server did not take it with the sale. */
    refused?: string;
};

/** What was taken for one single item. */
export type Taken = {
    photos: Photo[];
    /** The owner goes on without a required one. */
    skipped: boolean;
    /** How many are on their way to the server and back. */
    adding: number;
    /** Why the last chosen files were not added. */
    said: string[];
};

export const NOTHING: Taken = {
    photos: [],
    skipped: false,
    adding: 0,
    said: [],
};

/** One single item of a line; its key stays while others are removed. */
export type Piece = { key: string; taken: Taken };

/** One with what it asks for: the strictest of its item and of the add-ons taken with it (024 R4). */
export type AskedPiece = Piece & { asks: Asks };

/** The item asks for a photo that is neither there nor skipped. */
export const isMissing = (asks: Asks, { photos, skipped }: Taken) =>
    asks === 'required' && photos.length === 0 && !skipped;

/** "Helmet cleaning 2" for the second of several, or "Helmet cleaning 2, Rider set" in a package. */
export const pieceName = (
    name: string,
    at: number,
    of: number,
    within?: string,
) => (of === 1 ? name : `${name} ${at + 1}`) + (within ? `, ${within}` : '');

/** The photos of an item in the order they are sent; `piece` counts from 1. */
export const photosSent = (pieces: Piece[]) =>
    pieces.flatMap(({ key, taken }, at) =>
        taken.photos.map(({ sha256 }) => ({ key, piece: at + 1, sha256 })),
    );

/** The fields of the item in the sale. */
export const photoFields = (asks: Asks, pieces: Piece[]) => {
    const photos = photosSent(pieces);
    const skipped =
        asks === 'required' &&
        pieces.some(({ taken }) => taken.skipped && !taken.photos.length);

    return {
        ...(photos.length > 0 && {
            photos: photos.map(({ piece, sha256 }) => ({ piece, sha256 })),
        }),
        ...(skipped && { skip_photo: true }),
    };
};

/** `count` files are on their way; `left` more had no room. */
export const sending = (now: Taken, count: number, left: number): Taken => ({
    ...now,
    adding: now.adding + count,
    said:
        left > 0
            ? [
                  `An item holds up to ${MOST_OF_ONE} photos. ${left} ${left === 1 ? 'was' : 'were'} not added.`,
              ]
            : [],
});

/** The answer for the file `name`, which takes the place of the photo `instead` if there is one. */
export function arrived(
    now: Taken,
    name: string,
    answer: Photo | string,
    instead?: string,
): Taken {
    const adding = now.adding - 1;
    const say = (why: string) => ({
        ...now,
        adding,
        said: [...now.said, `${name}: ${why}`],
    });

    if (typeof answer === 'string') {
        return say(answer);
    }

    const same = now.photos.find((p) => p.sha256 === answer.sha256);

    if (same && !same.refused && same.sha256 !== instead) {
        return say('This photo is already here.');
    }

    // One that the server no longer had is kept again.
    const place = now.photos.findIndex(
        (p) => p.sha256 === (same?.sha256 ?? instead),
    );

    return {
        ...now,
        adding,
        skipped: false,
        photos:
            place < 0
                ? [...now.photos, answer]
                : now.photos.with(place, answer),
    };
}

/** The photo `sha256` could not be taken with the sale. */
export const refusedPhoto = (
    now: Taken,
    sha256: string,
    refused: string,
): Taken => ({
    ...now,
    photos: now.photos.map((p) =>
        p.sha256 === sha256 ? { ...p, refused } : p,
    ),
});

const NOT_SENT = 'It could not be sent. Try again.';

/** The photo that the server makes of `file` and keeps for a day; or the words for why not. */
export async function smallerPhoto(
    shopId: string,
    file: File,
    limit: PictureLimit,
): Promise<Photo | string> {
    if (file.size > limit.bytes) {
        return limit.message;
    }

    const body = new FormData();
    body.append('photo', file);

    try {
        const answer = await fetch(smallerPhotos.store.url(shopId), {
            method: 'POST',
            headers: { Accept: 'application/json', 'X-XSRF-TOKEN': token() },
            body,
        });

        if (!answer.ok) {
            const said = (await answer.json()) as {
                errors?: { photo?: string[] };
            };

            return said.errors?.photo?.[0] ?? NOT_SENT;
        }

        const sha256 = /[0-9a-f]{64}/.exec(answer.headers.get('ETag') ?? '');

        if (!sha256) {
            return NOT_SENT;
        }

        const photo = new Blob([await answer.arrayBuffer()], {
            type: 'image/jpeg',
        });

        return { sha256: sha256[0], url: await dataUrl(photo) };
    } catch {
        return NOT_SENT;
    }
}

/** What Inertia sends with its own requests. */
const token = () =>
    decodeURIComponent(
        /(?:^|; )XSRF-TOKEN=([^;]*)/.exec(document.cookie)?.[1] ?? '',
    );
