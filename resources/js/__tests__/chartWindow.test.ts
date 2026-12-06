import { describe, expect, it } from 'vitest';
import { clamp, panBy, wheelGesture, zoomAt } from '@/lib/chartWindow';

// 008 research R5: the window maths behind wheel, trackpad and pinch gestures.
const MIN = 60_000;
const HOUR = 3_600_000;
const limits = { min_ms: MIN, max_ms: 12 * HOUR };
const now = 100 * HOUR;
const past = { from_ms: now - 5 * HOUR, to_ms: now - 4 * HOUR };
const at = (w: { from_ms: number; to_ms: number }, f: number) =>
    w.from_ms + f * (w.to_ms - w.from_ms);

describe('zoom', () => {
    it('f008 AS3-1 zooming in keeps the time under the pointer where it was', () => {
        const w = zoomAt(past, 0.25, 0.5, limits, now);
        expect(w.to_ms - w.from_ms).toBe(HOUR / 2);
        expect(at(w, 0.25)).toBe(at(past, 0.25));
        expect(w.live).toBe(false);
    });

    it('f008 AS3-2 zooming out widens around the pointer up to the most', () => {
        const w = zoomAt(past, 0.75, 3, limits, now);
        expect(w.to_ms - w.from_ms).toBe(3 * HOUR);
        expect(at(w, 0.75)).toBe(at(past, 0.75));
        const widest = zoomAt(w, 0.5, 100, limits, now);
        expect(widest.to_ms - widest.from_ms).toBe(12 * HOUR);
    });

    it('f008 AS3-3 a one-minute window narrows no further', () => {
        const minute = { from_ms: now - 2 * HOUR, to_ms: now - 2 * HOUR + MIN };
        const w = zoomAt(minute, 0.5, 0.1, limits, now);
        expect(w.to_ms - w.from_ms).toBe(MIN);
        expect(at(w, 0.5)).toBe(at(minute, 0.5));
    });

    it('f008 AS3-4 widening past now ends at now and widens backwards', () => {
        const recent = {
            from_ms: now - HOUR - 30 * MIN,
            to_ms: now - 30 * MIN,
        };
        const w = zoomAt(recent, 0.9, 8, limits, now);
        expect(w.to_ms).toBe(now);
        expect(w.to_ms - w.from_ms).toBe(8 * HOUR);
        expect(w.live).toBe(true);
    });

    it('an end within a second of now is live and lands on now', () => {
        const w = clamp({ from_ms: now - HOUR, to_ms: now - 500 }, limits, now);
        expect(w).toEqual({
            from_ms: now - HOUR + 500,
            to_ms: now,
            live: true,
        });
        expect(clamp(past, limits, now).live).toBe(false);
    });
});

describe('pan', () => {
    const wheel = (deltaX: number, deltaY: number, shiftKey = false) =>
        wheelGesture(
            { deltaX, deltaY, deltaMode: 0, shiftKey, ctrlKey: false },
            400,
            0.5,
        );

    it('f008 AS4-1 a sideways scroll moves the window in proportion and keeps its length', () => {
        expect(wheel(-100, 0)).toEqual({ kind: 'pan', fraction: -0.25 });
        expect(wheel(-200, 0)).toEqual({ kind: 'pan', fraction: -0.5 });
        const w = panBy(past, -0.25, limits, now);
        expect(w.to_ms - w.from_ms).toBe(HOUR);
        expect(w.from_ms).toBe(past.from_ms - HOUR / 4);
        expect(w.live).toBe(false);
    });

    it('f008 AS4-2 shift and the wheel pan as a sideways scroll does', () => {
        expect(wheel(0, -100, true)).toEqual(wheel(-100, 0));
        expect(wheel(0, 80, true)).toEqual(wheel(80, 0));
    });

    it('f008 AS4-3 panning later from now does not pass now', () => {
        const live = { from_ms: now - HOUR, to_ms: now };
        const w = panBy(live, 0.5, limits, now);
        expect(w).toEqual({ ...live, live: true });
        const back = panBy(past, 10, limits, now);
        expect(back.to_ms).toBe(now);
        expect(back.to_ms - back.from_ms).toBe(HOUR);
    });
});

describe('SC-005', () => {
    it('f008 SC-005 1,000 random gesture sequences end within the limits and never after now', () => {
        let seed = 7;
        const random = () => {
            seed = (seed * 48_271) % 2_147_483_647;

            return seed / 2_147_483_647;
        };

        for (let run = 0; run < 1000; run++) {
            let w = clamp(past, limits, now);

            for (let step = 0; step < 30; step++) {
                w =
                    random() < 0.5
                        ? zoomAt(
                              w,
                              random(),
                              Math.exp((random() - 0.5) * 6),
                              limits,
                              now,
                          )
                        : panBy(w, (random() - 0.5) * 4, limits, now);
            }

            const len = w.to_ms - w.from_ms;
            expect(len).toBeGreaterThanOrEqual(MIN);
            expect(len).toBeLessThanOrEqual(12 * HOUR);
            expect(w.to_ms).toBeLessThanOrEqual(now);
        }
    });
});
