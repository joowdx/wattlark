import { dataUrl } from '@/lib/dataUrl';
import { servicePhotos } from '@/lib/routes';
import type { ServicePhotoState } from '@/types';

/** The large picture of a photo and its state now; no state when the server did not answer. */
export type LargePhoto = {
    state: ServicePhotoState | null;
    url: string | null;
};

/**
 * Loads the large picture of a photo. The server compares the file with what the tablet took and says
 * in a header whether it is still the same (021 AS5-2).
 */
export async function largePhoto(id: string): Promise<LargePhoto> {
    try {
        const answer = await fetch(servicePhotos.show.url(id));

        if (answer.status === 404) {
            return { state: 'missing', url: null };
        }

        const state = answer.headers.get('x-photo-state');

        if (!answer.ok || state === null) {
            return { state: null, url: null };
        }

        return {
            state: state as ServicePhotoState,
            url: await dataUrl(await answer.blob()),
        };
    } catch {
        return { state: null, url: null };
    }
}
