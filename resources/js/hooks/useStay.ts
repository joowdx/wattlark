import { useEffect } from 'react';
import { useOverlay } from '@/hooks/useOverlay';

/** While `needed`, the form cannot be closed and the browser asks before it closes the page. */
export function useStay(needed: boolean): void {
    const { setBusy } = useOverlay();

    useEffect(() => {
        if (!needed) {
            return;
        }

        const ask = (e: BeforeUnloadEvent) => e.preventDefault();
        setBusy(true);
        window.addEventListener('beforeunload', ask);

        return () => {
            setBusy(false);
            window.removeEventListener('beforeunload', ask);
        };
        // `setBusy` is the setter of a state.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [needed]);
}
