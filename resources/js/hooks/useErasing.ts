import { useState } from 'react';
import type { Erasing } from '@/lib/erasing';

/** Changes that take away photos or add-ons wait for a yes; `onErase` gets the keys of the single items (024 AS4-4). */
export function useErasing(onErase: (keys: string[]) => void) {
    const [asked, setAsked] = useState<{ erasing: Erasing; go: () => void }>();

    return {
        /** Does `go` at once when it erases nothing. */
        change: (erasing: Erasing | null, go: () => void) =>
            erasing ? setAsked({ erasing, go }) : go(),
        /** For the `EraseQuestion`. */
        question: {
            title: asked?.erasing.title,
            text: asked?.erasing.text,
            onGo: () => {
                if (asked) {
                    onErase(asked.erasing.keys);
                    asked.go();
                }
            },
            onKeep: () => setAsked(undefined),
        },
    };
}
