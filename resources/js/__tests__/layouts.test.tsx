import { cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import AppLayout from '@/layouts/AppLayout';
import AuthLayout from '@/layouts/AuthLayout';
import type * as Nav from '@/lib/nav';
import type { SharedProps } from '@/types';

// The two frames (T074): the bar shows only sections whose route exists, banners and flash
// show above the page, and a broken change history is the one red notice.

const state = vi.hoisted(() => ({
    props: {} as Partial<SharedProps>,
    routes: false,
}));

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({ props: state.props }),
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
    sectionHref: (section: string, shopId: number) =>
        state.routes ? `/shops/${shopId}/${section}` : null,
}));

const shop = {
    id: 1,
    name: 'Main St',
    time_zone: 'Europe/London',
    gap_threshold_s: 10,
};

function props(over: Partial<SharedProps> = {}): Partial<SharedProps> {
    return {
        owner: { login: 'owner' },
        shops: [shop],
        currentShop: shop,
        banners: [],
        flash: {},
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
    state.routes = false;
});

describe('AppLayout', () => {
    it('shows no bar until the section routes exist', () => {
        render(
            <AppLayout title="Status" section="status">
                <p>page</p>
            </AppLayout>,
        );

        expect(screen.queryByRole('navigation')).toBeNull();
        expect(screen.getByText('Main St')).toBeTruthy();
        expect(screen.getByText('page')).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Account' })).toBeTruthy();
    });

    it('marks the current section in both bars', () => {
        state.routes = true;
        render(
            <AppLayout title="Events" section="events">
                <p>page</p>
            </AppLayout>,
        );

        expect(
            screen.getAllByRole('navigation', { name: 'Main' }),
        ).toHaveLength(2);
        const current = screen
            .getAllByRole('link')
            .filter((a) => a.getAttribute('aria-current') === 'page');

        expect(current).toHaveLength(2);
        expect(
            current.every((a) => a.getAttribute('href') === '/shops/1/events'),
        ).toBe(true);
    });

    it('offers a shop switcher when there is more than one shop', () => {
        state.routes = true;
        state.props = props({
            shops: [shop, { ...shop, id: 2, name: 'Harbour Rd' }],
        });
        render(
            <AppLayout title="Status" section="status">
                <p>page</p>
            </AppLayout>,
        );

        expect(screen.getByRole('combobox', { name: 'Shop' })).toBeTruthy();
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
            flash: { success: 'Saved.' },
        });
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
});

describe('AuthLayout', () => {
    it('frames a sign-in form', () => {
        state.props = props({ flash: { error: 'Wrong login or password.' } });
        render(
            <AuthLayout title="Sign in" description="Owner account">
                <form aria-label="Sign in" />
            </AuthLayout>,
        );

        expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(
            'Sign in',
        );
        expect(screen.getByRole('alert').textContent).toBe(
            'Wrong login or password.',
        );
        expect(screen.getByText('On the shop network only.')).toBeTruthy();
    });
});
