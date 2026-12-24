import { useState } from 'react';

/** What opened a form: a menu's own button when one of the menu's items did. */
function openerNow(): HTMLElement | null {
    const active = document.activeElement as HTMLElement | null;
    const menuButton = active
        ?.closest('[role=menu]')
        ?.getAttribute('aria-labelledby');

    return menuButton ? document.getElementById(menuButton) : active;
}

/**
 * Remembers what had the focus when the form opened. The function it returns puts the focus
 * back there, or when that is no longer on the page, on its Add button (`data-add`) or the page.
 * The page does not scroll for it.
 */
export function useOpener(): () => void {
    const [opener] = useState(openerNow);

    return () => {
        const there = opener?.isConnected && opener !== document.body;
        const back = there
            ? opener
            : (document.querySelector<HTMLElement>('[data-add]') ??
              document.getElementById('main'));
        back?.focus({ preventScroll: true });
    };
}
