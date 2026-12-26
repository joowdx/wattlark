import { useEffect, useState } from 'react';

/** Fewer characters are in too many numbers (026 AS4-4). */
const ENOUGH = 4;
const PAUSE_MS = 300;

/** What is typed to find a payment by its number, searched when the typing pauses. */
export function usePaymentSearch(
    searched: string,
    search: (number: string) => void,
) {
    const [typed, setTyped] = useState(searched);
    const enough = typed.replace(/[\s-]/g, '').length >= ENOUGH;
    const wanted = enough ? typed.trim() : '';

    useEffect(() => {
        if (wanted !== searched) {
            const pause = setTimeout(() => search(wanted), PAUSE_MS);

            return () => clearTimeout(pause);
        }
    }, [wanted, searched, search]);

    return {
        typed,
        setTyped,
        tooShort: typed.trim() !== '' && !enough,
        searching: wanted !== searched,
    };
}
