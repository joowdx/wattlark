import { useCallback, useSyncExternalStore } from 'react';

/** Whether the window is wide enough for tables and pop-ups: 821 px, the frame's own limit, or `from`. */
export function useWide(from = 821): boolean {
    const wide = `(min-width: ${from}px)`;
    const subscribe = useCallback(
        (changed: () => void) => {
            const query = matchMedia(wide);
            query.addEventListener('change', changed);

            return () => query.removeEventListener('change', changed);
        },
        [wide],
    );

    return useSyncExternalStore(subscribe, () => matchMedia(wide).matches);
}
