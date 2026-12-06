/**
 * The window maths behind chart gestures (008 research R5). The limits come from the server's
 * `limits` prop and every window is checked again by the server when it loads.
 */
export type Span = { from_ms: number; to_ms: number };
export type Limits = { min_ms: number; max_ms: number };
export type Shown = Span & { live: boolean };

/** An end this close to now follows now. */
const LIVE_WITHIN_MS = 1000;

/** The length held within the limits, the end at most now, and live when it reaches now. */
export function clamp(w: Span, limits: Limits, now: number): Shown {
    const len = Math.min(
        limits.max_ms,
        Math.max(limits.min_ms, w.to_ms - w.from_ms),
    );
    const end = Math.min(w.to_ms, now);
    const live = now - end < LIVE_WITHIN_MS;
    const to_ms = live ? now : end;

    return { from_ms: to_ms - len, to_ms, live };
}

/**
 * Scale the window by `factor` (below 1 narrows) around the time at `anchor` (0 is the left
 * edge, 1 the right), which stays where it is unless the window would pass now.
 */
export function zoomAt(
    w: Span,
    anchor: number,
    factor: number,
    limits: Limits,
    now: number,
): Shown {
    const len = w.to_ms - w.from_ms;
    const next = Math.min(limits.max_ms, Math.max(limits.min_ms, len * factor));
    const at = w.from_ms + anchor * len;
    const from_ms = at - anchor * next;

    return clamp(
        shiftBefore({ from_ms, to_ms: from_ms + next }, now),
        limits,
        now,
    );
}

/** Move the window by `fraction` of its length (positive is later), never past now. */
export function panBy(
    w: Span,
    fraction: number,
    limits: Limits,
    now: number,
): Shown {
    const by = fraction * (w.to_ms - w.from_ms);

    return clamp(
        shiftBefore({ from_ms: w.from_ms + by, to_ms: w.to_ms + by }, now),
        limits,
        now,
    );
}

/** The same window moved back so it ends at now, if it ended after. */
function shiftBefore(w: Span, now: number): Span {
    const over = Math.max(0, w.to_ms - now);

    return { from_ms: w.from_ms - over, to_ms: w.to_ms - over };
}

/** One step of a gesture: zoom by `factor` around `anchor`, or pan by `fraction` of the window. */
export type Gesture =
    | { kind: 'zoom'; anchor: number; factor: number }
    | { kind: 'pan'; fraction: number };

export type WheelDelta = {
    deltaX: number;
    deltaY: number;
    deltaMode: number;
    shiftKey: boolean;
    ctrlKey: boolean;
};

const LINE_PX = 16;
const PAGE_PX = 800;
/** Zoom per pixel of wheel: one 100 px notch is about 1.2×. */
const WHEEL_K = 0.002;
/** Zoom per pixel of a trackpad pinch, which browsers report as a wheel with ctrl. */
const PINCH_K = 0.01;

/**
 * The gesture a wheel event over a chart `width` pixels wide makes, `anchor` being where the
 * pointer is. A pinch (ctrl) zooms; shift, or a mostly sideways scroll, pans by the distance
 * scrolled as a share of the width; otherwise the vertical wheel zooms.
 */
export function wheelGesture(
    e: WheelDelta,
    width: number,
    anchor: number,
): Gesture | null {
    const px = e.deltaMode === 1 ? LINE_PX : e.deltaMode === 2 ? PAGE_PX : 1;
    const dx = e.deltaX * px;
    const dy = e.deltaY * px;
    const sideways = e.shiftKey ? dx || dy : dx;

    if (!e.ctrlKey && (e.shiftKey || Math.abs(dx) > Math.abs(dy))) {
        return sideways === 0 || width <= 0
            ? null
            : { kind: 'pan', fraction: sideways / width };
    }

    if (dy === 0) {
        return null;
    }

    return {
        kind: 'zoom',
        anchor,
        factor: Math.exp(dy * (e.ctrlKey ? PINCH_K : WHEEL_K)),
    };
}
