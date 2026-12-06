import { cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import AppLayout from '@/layouts/AppLayout';
import AuthLayout from '@/layouts/AuthLayout';
import type * as Nav from '@/lib/nav';
import type { Flash, SharedProps } from '@/types';

// The two frames (T074), on the starter kit: the sidebar shows only sections whose route exists,
// banners and flash show above the page, and a broken change history is the one red notice.

const state = vi.hoisted(() => ({
    props: {} as Partial<SharedProps>,
    flash: {} as Flash,
    routes: false,
}));

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({ props: state.props, flash: state.flash }),
    Head: () => null,
    Link: ({
        href,
        children,
        ...rest
    }: {
        href: string;
        children: ReactNode;
        'aria-current'?: 'page';
    }) => (
        <a href={href} aria-current={rest['aria-current']}>
            {children}
        </a>
    ),
    router: { visit: vi.fn(), post: vi.fn() },
}));

vi.mock('@/lib/nav', async (original) => ({
    ...(await original<typeof Nav>()),
    sectionHref: (section: string, shopId: string) =>
        state.routes ? `/shops/${shopId}/${section}` : null,
}));

const shop = {
    id: '1',
    name: 'Main St',
    time_zone: 'Europe/London',
    gap_threshold_s: 10,
};

function props(over: Partial<SharedProps> = {}): Partial<SharedProps> {
    return {
        owner: { username: 'owner' },
        shops: [shop],
        currentShop: shop,
        banners: [],
        labels: {
            causes: {},
            kinds: {},
            states: {},
            account_status: {},
            machine_kinds: {},
        },
        ...over,
    } as Partial<SharedProps>;
}

afterEach(cleanup);

beforeEach(() => {
    state.props = props();
    state.flash = {};
    state.routes = false;
});

describe('AppLayout', () => {
    it('shows no sections until their routes exist', () => {
        render(
            <AppLayout title="Status" section="status">
                <p>page</p>
            </AppLayout>,
        );

        expect(screen.queryByRole('navigation', { name: 'Main' })).toBeNull();
        expect(screen.getAllByText('Main St').length).toBeGreaterThan(0);
        expect(screen.getByText('page')).toBeTruthy();
        expect(screen.getByRole('button', { name: /owner/ })).toBeTruthy();
    });

    it('marks the current section in the sidebar', () => {
        state.routes = true;
        render(
            <AppLayout title="Events" section="events">
                <p>page</p>
            </AppLayout>,
        );

        expect(
            screen.getAllByRole('navigation', { name: 'Main' }),
        ).toHaveLength(1);
        const current = screen
            .getAllByRole('link')
            .filter(
                (a) =>
                    a.tagName === 'A' &&
                    a.getAttribute('aria-current') === 'page',
            );

        expect(current).toHaveLength(1);
        expect(current[0].getAttribute('href')).toBe('/shops/1/events');
    });

    it('offers a shop switcher when there is more than one shop', () => {
        state.routes = true;
        state.props = props({
            shops: [shop, { ...shop, id: '2', name: 'Harbour Rd' }],
        });
        render(
            <AppLayout title="Status" section="status">
                <p>page</p>
            </AppLayout>,
        );

        expect(
            screen.getByRole('button', { name: 'Shop: Main St' }),
        ).toBeTruthy();
    });

    it('shows banners and flash, a broken history as an alert', () => {
        state.props = props({
            banners: [
                { kind: 'audit_broken', text: 'The change history is broken.' },
                {
                    kind: 'storage_low',
                    text: 'Storage is low.',
                    href: '/system',
                },
            ],
        });
        state.flash = { success: 'Saved.' };
        render(
            <AppLayout title="Status" section="status">
                <p>page</p>
            </AppLayout>,
        );

        expect(screen.getByRole('alert').textContent).toBe(
            'The change history is broken.',
        );
        expect(
            screen.getByRole('link', { name: 'Storage is low.' }),
        ).toBeTruthy();
        expect(screen.getByRole('status').textContent).toBe('Saved.');
    });

    it('shows a banner with no link as plain text (009 R6)', () => {
        const text =
            "The server lost its network at 2:05 PM; no machine can be read. Check the server's cable or Wi-Fi.";
        state.props = props({ banners: [{ kind: 'server_network', text }] });
        render(
            <AppLayout title="Status" section="status">
                <p>page</p>
            </AppLayout>,
        );

        expect(screen.getByText(text)).toBeTruthy();
        expect(screen.queryByRole('link', { name: text })).toBeNull();
    });
});

describe('AuthLayout', () => {
    it('frames a sign-in form', () => {
        state.props = props();
        state.flash = { error: 'Wrong username or password.' };
        render(
            <AuthLayout title="Sign in" description="Owner account">
                <form aria-label="Sign in" />
            </AuthLayout>,
        );

        expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(
            'Sign in',
        );
        expect(screen.getByRole('alert').textContent).toBe(
            'Wrong username or password.',
        );
        expect(screen.getByText('On the shop network only.')).toBeTruthy();
    });
});
