import { useCallback, useState } from 'react';

/** How many boxes of `size` pixels, `gap` apart, fit on one line of the element with the `ref`. */
export function useFits(size: number, gap: number) {
    const [fits, setFits] = useState(1);
    const ref = useCallback(
        (element: HTMLElement | null) => {
            if (!element) {
                return;
            }

            const observer = new ResizeObserver(([{ contentRect }]) =>
                setFits(
                    Math.max(
                        1,
                        Math.floor((contentRect.width + gap) / (size + gap)),
                    ),
                ),
            );
            observer.observe(element);

            return () => observer.disconnect();
        },
        [size, gap],
    );

    return { ref, fits };
}
