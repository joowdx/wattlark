import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FakeEventSource } from '@/__tests__/fakeEventSource';
import AppLayout from '@/layouts/AppLayout';
import AuthLayout from '@/layouts/AuthLayout';
import type * as Nav from '@/lib/nav';
import { SETUP } from '@/lib/setup';
import type { Flash, Frame, SharedProps } from '@/types';

// The two frames (T074; 011 US3): the side panel shows only sections whose route exists,
// banners and flash show above the page, and a broken change history is the one red notice.

const reload = vi.hoisted(() => vi.fn());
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
    router: { visit: vi.fn(), post: vi.fn(), reload },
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
    icon: null,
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

afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.unstubAllGlobals();
});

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

    it('marks the current section in the side panel', () => {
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
        // The other status region is the connection notice, empty while connected.
        expect(screen.getAllByRole('status').map((s) => s.textContent)).toEqual(
            ['', 'Saved.'],
        );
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

describe('the frame (011 US3)', () => {
    const NOW = Date.UTC(2026, 11, 24, 6, 0, 0);
    const MIN = 60_000;
    const washer = (n: number, code: string) => ({
        id: `m${n}`,
        name: `Washer ${n}`,
        kind: 'washer' as const,
        channel_id: `d${n}`,
        status: { code, since_ms: NOW - n * MIN },
    });

    function open(frame: Partial<Frame>, over: Partial<SharedProps> = {}) {
        state.routes = true;
        state.props = props({
            frame: {
                server_now_ms: NOW,
                machines: [],
                open_shift: null,
                ...frame,
            },
            labels: {
                causes: {},
                kinds: {},
                states: {},
                statuses: {
                    running: 'Running',
                    idle: 'Idle',
                    offline: 'Offline',
                    no_meter: 'No meter',
                },
            } as unknown as SharedProps['labels'],
            ...over,
        });

        return render(
            <AppLayout title="Events" section="events">
                <p>page</p>
            </AppLayout>,
        );
    }

    beforeEach(() => {
        reload.mockClear();
        FakeEventSource.all = [];
        vi.useFakeTimers({ now: NOW });
        vi.stubGlobal('EventSource', FakeEventSource);
    });

    it('f011 AS3-7 lists every machine with its word, each opening its page', () => {
        open({
            machines: [
                washer(1, 'running'),
                washer(2, 'offline'),
                { ...washer(3, 'x'), channel_id: null, status: null },
            ],
        });
        const list = screen.getByRole('navigation', { name: 'Your machines' });
        const links = within(list).getAllByRole('link');

        expect(links.map((a) => a.getAttribute('href'))).toEqual([
            '/shops/1/machines/m1/readings',
            '/shops/1/machines/m2/readings',
            '/shops/1/machines/m3/readings',
        ]);
        expect(links[0].textContent).toContain('Washer 1');
        expect(links[0].textContent).toContain('Running');
        expect(links[1].textContent).toContain('Offline');
        expect(links[2].textContent).toContain('No meter');
        expect(links[1].querySelector('[data-dimmed]')).toBeTruthy();
        // The page's own cards announce a change; the list would say it a second time.
        expect(list.closest('[aria-live]')).toBeNull();
        expect(list.querySelector('[aria-live]')).toBeNull();
    });

    it('f011 AS3-5 starts a picture in the list when the stream says Running', () => {
        open({ machines: [washer(1, 'idle')] });
        const list = screen.getByRole('navigation', { name: 'Your machines' });
        expect(list.querySelector('[data-moves]')).toBeNull();

        act(() => {
            const es = FakeEventSource.last();
            es.open();
            es.send('state', {
                channel_id: 'd1',
                machine_id: 'm1',
                state: 'recording',
                gap_cause: null,
                since_ms: NOW,
                status: { code: 'running', since_ms: NOW },
            });
            es.send('reading', { channel_id: 'd1', ts_ms: NOW, power_w: 1235 });
        });

        expect(list.querySelector('[data-moves]')).toBeTruthy();
        expect(list.textContent).toContain('Running');
        expect(list.textContent).toContain('1,235 W');
        expect(FakeEventSource.all).toHaveLength(1);
    });

    it('shows the open shift, three running machines and how many more', () => {
        open({
            open_shift: {
                id: 's1',
                attendant: 'jun',
                opened_ms: NOW - 60 * MIN,
                expected: { minor: 141500, text: '₱ 1,415.00' },
            },
            machines: [1, 2, 3, 4, 5].map((n) => washer(n, 'running')),
        });
        const bar = screen.getByRole('complementary', { name: 'Now' });

        expect(
            within(bar)
                .getByRole('link', { name: /jun's shift/ })
                .getAttribute('href'),
        ).toBe('/shifts/s1');
        expect(bar.textContent).toContain('Open since 5:00 AM');
        expect(bar.textContent).toContain('₱ 1,415.00');
        expect(bar.textContent).toContain('Washer 3');
        expect(bar.textContent).not.toContain('Washer 4');
        expect(
            within(bar)
                .getByRole('link', { name: '+2 more running' })
                .getAttribute('href'),
        ).toBe('/shops/1/status');
    });

    it('says when no shift is open', () => {
        open({});
        const bar = screen.getByRole('complementary', { name: 'Now' });

        expect(
            within(bar)
                .getByRole('link', { name: /No shift open/ })
                .getAttribute('href'),
        ).toBe('/shops/1/shifts');
        expect(bar.textContent).not.toContain('Expected cash');
    });

    it('counts voids, held records and stock on Sales', () => {
        open(
            {},
            {
                pendingVoids: 1,
                stockAlerts: 2,
                heldRecords: { waiting: 3, ever: true },
            },
        );

        expect(
            screen.getByRole('link', {
                name: /Sales.*1 void waiting, 3 held records, 2 products low or below zero/,
            }).textContent,
        ).toContain('6');
    });

    it('asks for a fresh frame every 30 s, but not behind another window', () => {
        open({});
        act(() => {
            vi.advanceTimersByTime(30_000);
        });
        expect(reload).toHaveBeenCalledTimes(1);
        expect(reload).toHaveBeenLastCalledWith(
            expect.objectContaining({ only: ['frame'], preserveErrors: true }),
        );

        const hidden = vi
            .spyOn(document, 'visibilityState', 'get')
            .mockReturnValue('hidden');
        act(() => {
            vi.advanceTimersByTime(90_000);
        });
        expect(reload).toHaveBeenCalledTimes(1);

        hidden.mockReturnValue('visible');
        fireEvent(document, new Event('visibilitychange'));
        expect(reload).toHaveBeenCalledTimes(2);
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

    it('f011 AS4-1 greets in large words beside the shop’s pictures', () => {
        state.props = props();
        state.flash = {};
        const { container } = render(
            <AuthLayout title="Sign in" heading="Your shop, live.">
                <form aria-label="Sign in" />
            </AuthLayout>,
        );

        expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(
            'Your shop, live.',
        );
        const wall = container.querySelector('[data-part=pictures]')!;
        expect(wall.getAttribute('aria-hidden')).toBe('true');
    });

    it('f011 AS4-8 has a washer and a dryer at work amid still pictures of the shop', () => {
        state.props = props();
        state.flash = {};
        const { container } = render(
            <AuthLayout title="Sign in">
                <form aria-label="Sign in" />
            </AuthLayout>,
        );
        const wall = container.querySelector('[data-part=pictures]')!;
        const machines = [
            ...wall.querySelectorAll(
                '[data-picture=washer], [data-picture=dryer]',
            ),
        ];

        expect(
            machines.map((machine) => machine.getAttribute('data-picture')),
        ).toEqual(['washer', 'dryer']);
        expect(machines[0].querySelector('[data-moves=water]')).toBeTruthy();
        expect(machines[1].querySelector('[data-moves=heat]')).toBeTruthy();
        const moving = [...wall.querySelectorAll('[data-moves]')];
        expect(
            moving.every((part) => machines.some((m) => m.contains(part))),
        ).toBe(true);

        const pages = [...wall.querySelectorAll('[data-setup-picture]')].map(
            (picture) => picture.getAttribute('data-setup-picture'),
        );
        // The wall is the app's too, and is from before the queues (028).
        expect(new Set(pages)).toEqual(
            new Set(Object.keys(SETUP).filter((page) => page !== 'queues')),
        );
        expect(
            wall.querySelectorAll('[data-picture=product]').length,
        ).toBeGreaterThan(12);
    });
});
