import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import AccountMenu from '@/layouts/AccountMenu';

// The highlight in the account menu (011 US5, contracts/routes.md): written by the page itself, so
// the change needs no request.

const router = vi.hoisted(() => ({
    visit: vi.fn(),
    post: vi.fn(),
    put: vi.fn(),
    reload: vi.fn(),
}));

vi.mock('@inertiajs/react', () => ({
    Link: 'a',
    router,
}));

const html = document.documentElement;
const fetch = vi.fn();
let cookie: ReturnType<typeof spy>;
const spy = () => vi.spyOn(document, 'cookie', 'set');

beforeEach(() => {
    html.dataset.accent = 'green';
    cookie = spy();
    vi.stubGlobal('fetch', fetch);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
    Reflect.deleteProperty(document, 'cookie');
    document.cookie = 'accent=; Path=/; Max-Age=0';
    delete html.dataset.accent;
});

function menu() {
    render(
        <AccountMenu
            username="owner"
            shops={[]}
            currentId={null}
            section="status"
        />,
    );
}

function open() {
    menu();
    fireEvent.keyDown(screen.getByRole('button', { name: 'Account: owner' }), {
        key: 'Enter',
    });
}

const choice = (name: string) => screen.getByRole('menuitemradio', { name });
const chosen = (name: string) => choice(name).getAttribute('aria-checked');

describe('the highlight (011 US5)', () => {
    it('f011 AS5-2 the highlight changes at once, with no request', () => {
        open();
        expect(screen.getByRole('group', { name: 'Highlight' })).toBeTruthy();
        expect([chosen('Green'), chosen('Amber')]).toEqual(['true', 'false']);

        fireEvent.click(choice('Amber'));

        expect(html.dataset.accent).toBe('amber');
        expect([chosen('Green'), chosen('Amber')]).toEqual(['false', 'true']);
        expect(cookie.mock.calls).toEqual([
            ['accent=amber; Path=/; SameSite=Lax; Max-Age=34560000'],
        ]);

        fireEvent.click(choice('Green'));

        expect(html.dataset.accent).toBe('green');
        expect(cookie).toHaveBeenLastCalledWith(
            'accent=green; Path=/; SameSite=Lax; Max-Age=34560000',
        );

        for (const send of [...Object.values(router), fetch]) {
            expect(send).not.toHaveBeenCalled();
        }
    });

    it.each([
        ['Amber', 'amber'],
        ['Sky', 'sky'],
    ])(
        'f011 AS5-2 it starts with the colour the page came with: %s',
        (name, accent) => {
            html.dataset.accent = accent;
            open();
            const checked = screen.getByRole('menuitemradio', {
                checked: true,
            });
            expect(checked.textContent).toBe(name);
        },
    );

    it('f011 AS5-2 sky is a choice too', () => {
        open();
        fireEvent.click(choice('Sky'));

        expect(html.dataset.accent).toBe('sky');
        expect(chosen('Sky')).toBe('true');
        expect(cookie).toHaveBeenLastCalledWith(
            'accent=sky; Path=/; SameSite=Lax; Max-Age=34560000',
        );
    });

    it('f011 AS5-3 a visit renews the choice, and never makes one', () => {
        menu();
        expect(cookie).not.toHaveBeenCalled();
        cleanup();

        document.cookie = 'accent=amber; Path=/';
        html.dataset.accent = 'amber';
        cookie.mockClear();
        menu();
        expect(cookie.mock.calls).toEqual([
            ['accent=amber; Path=/; SameSite=Lax; Max-Age=34560000'],
        ]);
    });

    it('f011 AS5-2 it still switches when the browser refuses cookies', () => {
        const refuse = () => {
            throw new DOMException('denied', 'SecurityError');
        };
        Object.defineProperty(document, 'cookie', {
            configurable: true,
            get: refuse,
            set: refuse,
        });

        open();
        fireEvent.click(choice('Amber'));

        expect(html.dataset.accent).toBe('amber');
        expect(chosen('Amber')).toBe('true');
    });
});
