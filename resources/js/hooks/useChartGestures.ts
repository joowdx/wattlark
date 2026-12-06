import { useEffect, useRef } from 'react';
import type { RefObject } from 'react';
import { wheelGesture } from '@/lib/chartWindow';
import type { Gesture } from '@/lib/chartWindow';

type Point = { x: number; y: number };

/** Safari's trackpad pinch event, which the DOM types do not carry. */
type SafariGesture = UIEvent & { scale: number; clientX: number };

/**
 * Wheel, trackpad and two-finger gestures over `ref`, handed to `onGesture` once per animation
 * frame (008 research R5). The page under the chart does not scroll while they happen; one finger
 * is left to the chart's read-out and to vertical page scrolling (`touch-action: pan-y`).
 */
export function useChartGestures(
    ref: RefObject<HTMLElement | null>,
    onGesture: (g: Gesture) => void,
) {
    const handler = useRef(onGesture);

    useEffect(() => {
        handler.current = onGesture;
    });

    useEffect(() => {
        const el = ref.current;

        if (!el) {
            return;
        }

        let queued: Gesture[] = [];
        let frame = 0;
        const send = (g: Gesture) => {
            queued.push(g);
            frame ||= requestAnimationFrame(() => {
                const now = queued;
                queued = [];
                frame = 0;
                now.forEach((q) => handler.current(q));
            });
        };
        const across = (clientX: number) => {
            const box = el.getBoundingClientRect();

            return {
                at: Math.min(1, Math.max(0, (clientX - box.left) / box.width)),
                width: box.width,
            };
        };

        const wheel = (e: WheelEvent) => {
            e.preventDefault();
            const { at, width } = across(e.clientX);
            const g = wheelGesture(e, width, at);

            if (g) {
                send(g);
            }
        };

        let scale = 1;
        const gestureStart = (e: Event) => {
            e.preventDefault();
            scale = 1;
        };
        const gestureChange = (e: Event) => {
            e.preventDefault();
            const g = e as SafariGesture;
            send({
                kind: 'zoom',
                anchor: across(g.clientX).at,
                factor: scale / g.scale,
            });
            scale = g.scale;
        };

        const fingers = new Map<number, Point>();
        const down = (e: PointerEvent) => {
            if (e.pointerType === 'touch') {
                fingers.set(e.pointerId, { x: e.clientX, y: e.clientY });
            }
        };
        const move = (e: PointerEvent) => {
            if (fingers.size !== 2 || !fingers.has(e.pointerId)) {
                return;
            }

            const [a, b] = [...fingers.values()];
            fingers.set(e.pointerId, { x: e.clientX, y: e.clientY });
            const [c, d] = [...fingers.values()];
            const before = Math.hypot(a.x - b.x, a.y - b.y);
            const after = Math.hypot(c.x - d.x, c.y - d.y);
            const { at, width } = across((c.x + d.x) / 2);

            if (before > 0 && after > 0) {
                send({ kind: 'zoom', anchor: at, factor: before / after });
            }

            send({
                kind: 'pan',
                fraction: -((c.x + d.x - a.x - b.x) / 2) / width,
            });
        };
        const up = (e: PointerEvent) => fingers.delete(e.pointerId);

        el.addEventListener('wheel', wheel, { passive: false });
        el.addEventListener('gesturestart', gestureStart);
        el.addEventListener('gesturechange', gestureChange);
        el.addEventListener('pointerdown', down);
        el.addEventListener('pointermove', move);
        el.addEventListener('pointerup', up);
        el.addEventListener('pointercancel', up);

        return () => {
            cancelAnimationFrame(frame);
            el.removeEventListener('wheel', wheel);
            el.removeEventListener('gesturestart', gestureStart);
            el.removeEventListener('gesturechange', gestureChange);
            el.removeEventListener('pointerdown', down);
            el.removeEventListener('pointermove', move);
            el.removeEventListener('pointerup', up);
            el.removeEventListener('pointercancel', up);
        };
    }, [ref]);
}
