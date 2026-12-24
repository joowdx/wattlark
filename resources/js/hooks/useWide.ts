import { useSyncExternalStore } from 'react';

const WIDE = '(min-width: 821px)';

function subscribe(changed: () => void) {
    const query = matchMedia(WIDE);
    query.addEventListener('change', changed);

    return () => query.removeEventListener('change', changed);
}

/** Whether the window is wide enough for tables and pop-ups (821 px, the frame's own limit). */
export function useWide(): boolean {
    return useSyncExternalStore(subscribe, () => matchMedia(WIDE).matches);
}
