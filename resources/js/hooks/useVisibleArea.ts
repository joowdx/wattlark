import { useEffect, useState } from 'react';

type Area = { height: number; top: number; bottom: number };

/** Zooming in with two fingers also shrinks what is visible, but must not shrink the form. */
function areaNow(): Area {
    const view = window.visualViewport;

    if (!view || view.scale !== 1) {
        return { height: window.innerHeight, top: 0, bottom: 0 };
    }

    return {
        height: view.height,
        top: view.offsetTop,
        bottom: Math.max(0, window.innerHeight - view.offsetTop - view.height),
    };
}

/** The part of the window that a phone's keyboard leaves, in pixels. */
export function useVisibleArea(): Area {
    const [area, setArea] = useState(areaNow);

    useEffect(() => {
        const changed = () => setArea(areaNow());
        const view = window.visualViewport;
        window.addEventListener('resize', changed);
        view?.addEventListener('resize', changed);
        view?.addEventListener('scroll', changed);

        return () => {
            window.removeEventListener('resize', changed);
            view?.removeEventListener('resize', changed);
            view?.removeEventListener('scroll', changed);
        };
    }, []);

    return area;
}
