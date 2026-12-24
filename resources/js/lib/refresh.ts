import { router } from '@inertiajs/react';
import type { Flash } from '@/types';

// Props the page asks for again by itself. Inertia takes the flash of every response, and a
// response to such a request has none, so the one on screen is put back: a code shown once
// must not vanish because the side list was brought up to date.

let shown: Flash = {};

/** Records the flash now on screen, for the next `refresh`. */
export function showsFlash(flash: Flash): void {
    shown = flash;
}

/** Asks the server for these shared props alone; what is typed and shown stays. */
export function refresh(only: string[]): void {
    router.reload({
        only,
        preserveErrors: true,
        onBeforeUpdate: (next) => {
            next.flash = shown;
        },
    });
}
