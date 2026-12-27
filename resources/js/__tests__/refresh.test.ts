import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { refresh, watchVisits } from '@/lib/refresh';

type Told = (event: { detail: { visit: { async: boolean } } }) => void;

const { listeners, reload } = vi.hoisted(() => ({
    listeners: new Map<string, unknown>(),
    reload: vi.fn(),
}));
vi.mock('@inertiajs/react', () => ({
    router: {
        on: (event: string, listener: Told) => listeners.set(event, listener),
        reload,
    },
}));

const told = (name: string, async = false) =>
    (listeners.get(name) as Told)({ detail: { visit: { async } } });
const asked = () => reload.mock.calls.map(([{ only }]) => only);

watchVisits();
beforeEach(() => {
    vi.useFakeTimers();
    reload.mockClear();
});
afterEach(() => vi.useRealTimers());

describe('refresh', () => {
    it('asks at once when nothing is being sent', () => {
        told('start', true);
        refresh(['orders']);

        expect(asked()).toEqual([['orders']]);
    });

    it('f028 AS3-3 leaves the message of a step to the step', () => {
        told('start');
        refresh(['orders', 'machines']);
        refresh(['orders', 'till']);
        expect(asked()).toEqual([]);

        told('finish');
        vi.runAllTimers();
        expect(asked()).toEqual([['orders', 'machines', 'till']]);
    });

    it('waits for the visit that takes the place of another', () => {
        told('start');
        refresh(['orders']);
        told('finish');
        told('start');
        vi.runAllTimers();
        expect(asked()).toEqual([]);

        told('finish');
        vi.runAllTimers();
        expect(asked()).toEqual([['orders']]);
    });
});
