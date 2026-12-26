import { useEffect, useRef } from 'react';

/** Moves the focus to the first element that takes it, of those the next drawing brings or keeps. */
export function useFocusOnceDrawn() {
    const wanted = useRef<string[]>([]);

    useEffect(() => {
        wanted.current.some((id) => {
            document.getElementById(id)?.focus();

            return document.activeElement?.id === id;
        });
        wanted.current = [];
    });

    return (...ids: string[]) => {
        wanted.current = ids;
    };
}
