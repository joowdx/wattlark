import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import ShopsSettings from '@/pages/Shops/Settings';
import { inShop, wideWindow } from './setupPages';

// The shop's currency stops changing at its first sale (003 research R3).

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

/** The currency's dropdown, drawn after a refused change to dollars. */
function currency(locked: boolean) {
    render(
        <ShopsSettings
            time_zones={['Asia/Manila']}
            old={{ currency: 'USD' }}
            currency_locked={locked}
        />,
    );

    return screen.getByRole<HTMLButtonElement>('combobox', {
        name: 'Currency',
    });
}
const sent = () =>
    document.querySelector<HTMLInputElement>('input[name=currency]')!.value;

describe('the currency of a shop', () => {
    it('f003 R3 is a dropdown to pick from before the first sale', () => {
        const list = currency(false);

        expect(list.disabled).toBe(false);
        expect(list.textContent).toContain('USD');
        expect(sent()).toBe('USD');
    });

    it('f003 R3 is the same dropdown, disabled, once there is a sale, and still sent', () => {
        const list = currency(true);

        expect(list.disabled).toBe(true);
        expect(list.textContent).toContain('PHP');
        expect(sent()).toBe('PHP');
        expect(
            document.getElementById(list.getAttribute('aria-describedby')!)
                ?.textContent,
        ).toBe('Fixed: this shop has sales in it.');
    });
});
