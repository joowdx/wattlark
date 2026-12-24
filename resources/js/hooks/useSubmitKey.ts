import { useCallback, useRef } from 'react';
import { newKey } from '@/lib/submitKey';

/**
 * The key a save goes by. The same contents sent again go by the same key, so they are saved once;
 * other contents are another save, so they are never answered with the first one.
 */
export function useSubmitKey(): (contents: unknown) => string {
    const tried = useRef<{ what: string; key: string }>(null);

    return useCallback((contents) => {
        const what = JSON.stringify(contents);

        if (tried.current?.what !== what) {
            tried.current = { what, key: newKey() };
        }

        return tried.current.key;
    }, []);
}
