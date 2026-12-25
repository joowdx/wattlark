import {
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import FitPlug from '@/components/FitPlug';
import type { UnassignedPlug } from '@/components/UnassignedPlugs';
import type { StatusMachine } from '@/types/status';
import { inShop, wideWindow } from './setupPages';

// Fit a plug, over Status (019 contracts/web-ui.md "Fit a plug").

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

const spare = (n: number): UnassignedPlug => ({
    id: `d${n}`,
    mac: `AA:BB:CC:DD:EE:0${n}`,
    model: 'P110M',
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
    device: null,
    cycle: null,
    cycles_today: 0,
    load: null,
    status: { code: 'no_plug', since_ms: 0 },
});

const asked = () => screen.queryByText('Throw away your changes?') !== null;
const cancel = () =>
    fireEvent.keyDown(document.activeElement!, { key: 'Escape' });

describe('Fit a plug', () => {
    const onClose = vi.fn();
    const form = (plugs: UnassignedPlug[], machines: StatusMachine[]) => (
        <FitPlug
            from={{ plugId: 'd2' }}
            plugs={plugs}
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
        expect(chosen()).toEqual({ device_id: 'd2', machine_id: 'm1' });

        // The plug was put on a machine meanwhile, and that machine was the one chosen.
        rerender(form([spare(1)], [bare(2)]));
        expect(chosen()).toEqual({ device_id: 'd1', machine_id: 'm2' });
        cancel();

        expect(asked()).toBe(false);
        await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    });

    it('f019 AS4-7 still asks before it throws away what the owner chose', () => {
        const { rerender } = render(
            form([spare(1), spare(2), spare(3)], [bare(1)]),
        );
        rerender(form([spare(1), spare(3)], [bare(1)]));
        fireEvent.keyDown(screen.getByLabelText('Plug'), { key: 'ArrowDown' });
        fireEvent.keyDown(screen.getByRole('option', { name: /EE:03/ }), {
            key: 'Enter',
        });
        expect(chosen()).toEqual({ device_id: 'd3', machine_id: 'm1' });
        cancel();

        expect(asked()).toBe(true);
        expect(onClose).not.toHaveBeenCalled();
    });
});
