import { router } from '@inertiajs/react';
import type { Flash } from '@/types';

// Props the page asks for again by itself. Inertia takes the flash of every response, and a
// response to such a request has none, so the one on screen is put back: a code shown once
// must not vanish because the side list was brought up to date.
//
// The server gives a flash to the first request after it, whichever that is. The live stream tells
// of a save before the save is answered, so a request sent then would take the answer's flash: it
// waits until what the owner sent is done.

let shown: Flash = {};
let sent = 0;
const waiting = new Set<string>();

/** Follows what the owner sends, for `refresh` to wait for; called once, as the app starts. */
export function watchVisits(): void {
    router.on('start', ({ detail }) => {
        if (!detail.visit.async) {
            sent += 1;
        }
    });
    router.on('finish', ({ detail }) => {
        if (!detail.visit.async) {
            sent -= 1;
            // A visit that takes the place of this one starts right after it.
            setTimeout(refreshWaiting);
        }
    });
}

function refreshWaiting(): void {
    if (sent === 0 && waiting.size > 0) {
        const only = [...waiting];
        waiting.clear();
        refresh(only);
    }
}

/** Records the flash now on screen, for the next `refresh`. */
export function showsFlash(flash: Flash): void {
    shown = flash;
}

/** Asks the server for these shared props alone; what is typed and shown stays. */
export function refresh(only: string[]): void {
    if (sent > 0) {
        only.forEach((prop) => waiting.add(prop));

        return;
    }

    router.reload({
        only,
        preserveErrors: true,
        onBeforeUpdate: (next) => {
            next.flash = shown;
        },
    });
}
