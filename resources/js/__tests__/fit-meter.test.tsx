import {
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import FitMeter from '@/components/FitMeter';
import type { FreeChannel } from '@/components/MetersWithoutMachine';
import type { StatusMachine } from '@/types/status';
import { IN_SOCKET, inShop, wideWindow } from './setupPages';

// Fit a meter, over Status (019 contracts/web-ui.md "Fit a meter").

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
    Element.prototype.hasPointerCapture ??= () => false;
    Element.prototype.scrollIntoView ??= () => {};
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const spare = (n: number): FreeChannel => ({
    id: `d${n}`,
    channel_id: `c${n}`,
    mac: `AA:BB:CC:DD:EE:0${n}`,
    maker: 'Tapo',
    // Each its own, so that a test can choose it.
    model: `P11${n}M`,
    kind: IN_SOCKET,
    name: null,
    channel: 1,
    channels: 1,
    ip: null,
    state: 'recording',
    gap_cause: null,
    since_ms: 0,
    reading: null,
});
const bare = (n: number): StatusMachine => ({
    id: `m${n}`,
    name: `Dryer ${n}`,
    kind: 'dryer',
    meter: null,
    cycle: null,
    cycles_today: 0,
    load: null,
    status: { code: 'no_meter', since_ms: 0 },
});

const asked = () => screen.queryByText('Throw away your changes?') !== null;
const cancel = () =>
    fireEvent.keyDown(document.activeElement!, { key: 'Escape' });

describe('Fit a meter', () => {
    const onClose = vi.fn();
    const form = (channels: FreeChannel[], machines: StatusMachine[]) => (
        <FitMeter
            from={{ channelId: 'c2' }}
            channels={channels}
            machines={machines}
            onClose={onClose}
        />
    );
    const chosen = () =>
        Object.fromEntries(new FormData(document.querySelector('form')!));

    beforeEach(() => onClose.mockClear());

    it('f019 AS4-7 closes at once when only the page changed what is chosen', async () => {
        const { rerender } = render(
            form([spare(1), spare(2)], [bare(1), bare(2)]),
        );
        expect(chosen()).toEqual({ channel_id: 'c2', machine_id: 'm1' });

        // The meter was put on a machine meanwhile, and that machine was the one chosen.
        rerender(form([spare(1)], [bare(2)]));
        expect(chosen()).toEqual({ channel_id: 'c1', machine_id: 'm2' });
        cancel();

        expect(asked()).toBe(false);
        await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    });

    it('f019 AS4-7 still asks before it throws away what the owner chose', () => {
        const { rerender } = render(
            form([spare(1), spare(2), spare(3)], [bare(1)]),
        );
        rerender(form([spare(1), spare(3)], [bare(1)]));
        fireEvent.keyDown(screen.getByLabelText('Meter'), { key: 'ArrowDown' });
        fireEvent.keyDown(screen.getByRole('option', { name: /^Tapo P113M/ }), {
            key: 'Enter',
        });
        expect(chosen()).toEqual({ channel_id: 'c3', machine_id: 'm1' });
        cancel();

        expect(asked()).toBe(true);
        expect(onClose).not.toHaveBeenCalled();
    });
});
