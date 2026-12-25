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

/** The form, drawn after a refused change to dollars. */
const settings = (locked: boolean) =>
    render(
        <ShopsSettings
            time_zones={['Asia/Manila']}
            old={{ currency: 'USD' }}
            currency_locked={locked}
            icon_limit={{ bytes: 10, message: 'Too large.' }}
        />,
    );
const sent = () =>
    document.querySelector<HTMLInputElement>('input[name=currency]')!.value;
const hintOf = (field: HTMLElement) =>
    document.getElementById(field.getAttribute('aria-describedby')!)
        ?.textContent;

describe('the settings of a shop', () => {
    it('f003 R3 the currency is a dropdown to pick from before the first sale', () => {
        settings(false);

        const list = screen.getByRole('combobox', { name: 'Currency' });
        expect(list.textContent).toContain('USD');
        expect(sent()).toBe('USD');
    });

    it('f003 R3 the currency can be read, not changed, once there is a sale, and is still sent', () => {
        settings(true);

        const field = screen.getByRole<HTMLInputElement>('textbox', {
            name: 'Currency',
        });
        expect(field.readOnly).toBe(true);
        expect(field.disabled).toBe(false);
        expect(field.value).toContain('PHP');
        expect(hintOf(field)).toBe('Fixed: this shop has sales in it.');
        expect(sent()).toBe('PHP');
    });

    it('every field says what it is for', () => {
        settings(false);

        for (const name of [
            'Shop name',
            'Time zone',
            'Gap after (seconds)',
            'Currency',
        ]) {
            expect(hintOf(screen.getByLabelText(name)), name).toBeTruthy();
        }
    });
});
