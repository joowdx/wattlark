import { dataUrl } from '@/lib/dataUrl';
import { smallerPhotos } from '@/lib/routes';
import type { Asks } from '@/types';

// Photos of what a customer leaves, on a line of a sale at the Counter (021 US2, research R9).

export const MOST_ON_A_LINE = 5;
/** The number of files that the server takes in one form. */
export const MOST_IN_A_SALE = 20;

/** The largest file the server takes, and its words for a larger one. */
export type PictureLimit = { bytes: number; message: string };

/** One made smaller by the server, and its `data:` address. */
export type Photo = { file: File; url: string };

/** What was taken for one item of a line. */
export type Taken = {
    photos: Photo[];
    /** The owner goes on without a required one. */
    skipped: boolean;
    /** One is on its way to the server and back. */
    adding: boolean;
};

export const NOTHING: Taken = { photos: [], skipped: false, adding: false };

/** The item asks for a photo that is neither there nor skipped. */
export const isMissing = (asks: Asks, { photos, skipped }: Taken) =>
    asks === 'required' && photos.length === 0 && !skipped;

/** The fields of the item in the sale; its photos go into `files`, which all lines share. */
export const photoFields = (asks: Asks, taken: Taken, files: File[]) => {
    if (taken.photos.length > 0) {
        const first = files.length;
        files.push(...taken.photos.map(({ file }) => file));

        return { photos: taken.photos.map((_, i) => first + i) };
    }

    return asks === 'required' && taken.skipped ? { skip_photo: true } : {};
};

const NOT_SENT = 'It could not be sent. Try again.';

/** The photo that the server makes of `file`, which it does not keep; or its words for why not. */
export async function smallerPhoto(
    shopId: string,
    file: File,
): Promise<Photo | string> {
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

        const type = 'image/jpeg';
        const photo = new File([await answer.arrayBuffer()], 'photo.jpg', {
            type,
        });

        return { file: photo, url: await dataUrl(photo) };
    } catch {
        return NOT_SENT;
    }
}

/** What Inertia sends with its own requests. */
const token = () =>
    decodeURIComponent(
        /(?:^|; )XSRF-TOKEN=([^;]*)/.exec(document.cookie)?.[1] ?? '',
    );
