import { createContext, useContext, useEffect } from 'react';

/** What the parts of an open form ask of the overlay around them (016 contracts/web-ui.md). */
export type Overlay = {
    /** The shape it opened in: a dialog, or a sheet from the bottom. */
    wide: boolean;
    /** Something in it is being saved, so nothing may close it. */
    busy: boolean;
    setBusy: (busy: boolean) => void;
    /** Closes without asking. */
    close: () => void;
    /** Closes, or does what is given in its place, after asking when something typed is not saved. */
    leave: (then?: () => void) => void;
    /** Notes what a form holds, as the state that needs no saving. */
    settle: (form: HTMLFormElement, held?: string) => void;
    /** Leaves a form that is gone out of the question. */
    forget: (form: HTMLFormElement) => void;
};

export const OverlayContext = createContext<Overlay | null>(null);

export function useOverlay(): Overlay {
    const overlay = useContext(OverlayContext);

    if (!overlay) {
        throw new Error('A part of a form is outside its FormOverlay.');
    }

    return overlay;
}

/**
 * Has the overlay ask before it throws away what is typed in this form. `replaced` changes when the
 * page put something else in it, which is not a change by the owner.
 */
export function useKept(form: () => HTMLFormElement, replaced?: number): void {
    const { settle, forget } = useOverlay();

    useEffect(() => {
        const element = form();
        settle(element);

        return () => forget(element);
        // What a form holds is noted when it appears, and not each time it is drawn.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [replaced]);
}

/** Everything a form would send, hidden fields set by React included; a file by its name. */
export function heldBy(form: HTMLFormElement): string {
    return JSON.stringify(
        [...new FormData(form)].map(([field, value]) => [
            field,
            value instanceof File ? value.name : value,
        ]),
    );
}
