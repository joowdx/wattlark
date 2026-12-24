import { useEffect, useState } from 'react';

export type Highlight = 'green' | 'amber';

const root = document.documentElement;
const FOUR_HUNDRED_DAYS_S = 400 * 24 * 60 * 60;

function shown(): Highlight {
    return root.dataset.accent === 'amber' ? 'amber' : 'green';
}

/** Kept by this browser and read by the server on the next page load (011 contracts/routes.md). */
function remember(highlight: Highlight) {
    try {
        document.cookie = `accent=${highlight}; Path=/; SameSite=Lax; Max-Age=${FOUR_HUNDRED_DAYS_S}`;
    } catch {
        // A browser that keeps nothing: the colour lasts until the page is loaded again.
    }
}

function chosenBefore(): boolean {
    try {
        return /(^|; )accent=/.test(document.cookie);
    } catch {
        return false;
    }
}

/** The highlight colour of the page, and how to change it at once, with no request. */
export function useHighlight(): [Highlight, (next: Highlight) => void] {
    const [highlight, setHighlight] = useState(shown);

    // Browsers drop a cookie after 400 days, so each visit starts that time again.
    useEffect(() => {
        if (chosenBefore()) {
            remember(shown());
        }
    }, []);

    function choose(next: Highlight) {
        root.dataset.accent = next;
        remember(next);
        setHighlight(next);
    }

    return [highlight, choose];
}
