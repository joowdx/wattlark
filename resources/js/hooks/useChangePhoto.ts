import { router, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';
import type { FormErrors } from '@/components/FormError';
import { useSubmitKey } from '@/hooks/useSubmitKey';
import { smallerPhoto } from '@/lib/linePhotos';
import type { PictureLimit } from '@/lib/linePhotos';
import type { Single } from '@/lib/queue';
import { orderPhotos } from '@/lib/routes';
import type { ServicePhoto, SharedProps } from '@/types';

type Change = {
    /** The photo that goes. */
    removes?: ServicePhoto;
    /** The new one, instead of it or as one more. */
    file?: File;
};

export type ChangePhoto = {
    /** The key of the single item whose change is on its way. */
    sending: string | null;
    /** Nothing can be changed now. */
    busy: boolean;
    /** Why the last change was not made; no words when the server could not be reached. */
    said: { key: string; why: string | null } | null;
    send: (single: Single, change: Change) => void;
};

const NOT_CHANGED = 'The photo was not changed.';

/** Changes one photo of an order at a time (021 R22). */
export function useChangePhoto(
    orderId: string,
    limit: PictureLimit,
    { onStart, onFinish }: { onStart: () => void; onFinish: () => void },
): Omit<ChangePhoto, 'busy'> {
    const { currentShop } = usePage<SharedProps>().props;
    const [sending, setSending] = useState<string | null>(null);
    const [said, setSaid] = useState<ChangePhoto['said']>(null);
    const underway = useRef(false);
    const keyOf = useSubmitKey();

    async function send(single: Single, { removes, file }: Change) {
        // A second click comes before the page shows that the first is on its way.
        if (underway.current) {
            return;
        }

        const { key, line, part, piece, photos } = single;
        const say = (why: string | null) => setSaid({ key, why });
        const finish = () => {
            underway.current = false;
            setSending(null);
            onFinish();
        };
        const notReached = () => {
            say(null);

            return false;
        };
        underway.current = true;
        setSending(key);
        setSaid(null);
        onStart();
        const draft =
            file && (await smallerPhoto(currentShop!.id, file, limit));

        if (typeof draft === 'string') {
            say(draft);
            finish();

            return;
        }

        const change = {
            line,
            part,
            piece,
            removes: removes?.sha256 ?? null,
            adds: draft?.sha256 ?? null,
        };
        // The same change of other photos is another change.
        const submit_key = keyOf([orderId, change, photos.map((p) => p.id)]);

        router.post(
            orderPhotos.store.url(orderId),
            { submit_key, ...change },
            {
                preserveScroll: true,
                onError: (refused: FormErrors) => {
                    const { _form, adds, removes, piece } = refused;
                    say(_form ?? adds ?? removes ?? piece ?? NOT_CHANGED);
                },
                onNetworkError: notReached,
                onHttpException: ({ status }) =>
                    status >= 500 ? notReached() : undefined,
                onFinish: finish,
            },
        );
    }

    return {
        sending,
        said,
        send: (single, change) => void send(single, change),
    };
}
