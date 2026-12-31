import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Phones from '@/pages/Phones';
import type { PhoneRow } from '@/types';

// Records of a tablet that never arrived (013 AS5-6), named with when their neighbours were made.

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@/components/SetupHeader', () => ({ default: () => null }));

vi.mock('@inertiajs/react', () => ({
    Form: () => null,
    router: {},
    usePage: () => ({
        props: { currentShop: { id: 'shop-1', time_zone: 'Asia/Manila' } },
        flash: {},
    }),
}));

afterEach(cleanup);

const at = (time: string) => Date.parse(`2026-12-24T${time}:00+08:00`);

const phone = (
    missing: PhoneRow['missing'],
    more: Partial<PhoneRow> = {},
): PhoneRow => ({
    id: 'p1',
    name: 'Counter 1',
    enrolled_ms: at('08:00'),
    last_seen_ms: null,
    app_name: null,
    update_ready: false,
    revoked_ms: null,
    missing,
    online: false,
    waiting: 0,
    offline: [],
    uncertain: 0,
    ...more,
});

const Page = ({
    phones,
    newest = null,
}: {
    phones: PhoneRow[];
    newest?: string | null;
}) => (
    <Phones
        phones={phones}
        fingerprint="abcd"
        newest_release={newest}
        server_version="0.4.0"
    />
);

const show = (missing: PhoneRow['missing']) => {
    vi.setSystemTime(at('18:00'));
    render(<Page phones={[phone(missing)]} />);

    return screen
        .queryAllByText(/missing/)
        .map((line) => line.textContent?.replaceAll('\u202f', ' '));
};

describe('missing records', () => {
    afterEach(() => vi.useRealTimers());

    it('f013 AS5-6 names a missing record and when its neighbours were made', () => {
        const lines = show([
            {
                first: 3,
                last: 3,
                after_ms: at('14:05'),
                before_ms: at('14:10'),
            },
        ]);

        expect(lines).toEqual([
            'Record 3 is missing, made between 2:05 PM and 2:10 PM.',
        ]);
    });

    it('f013 AS5-6 names several in a row at once, and those before the first', () => {
        const lines = show([
            { first: 1, last: 2, after_ms: null, before_ms: at('14:05') },
            {
                first: 4,
                last: 6,
                after_ms: at('14:05'),
                before_ms: at('14:10'),
            },
        ]);

        expect(lines).toEqual([
            'Records 1 to 2 are missing, made before 2:05 PM.',
            'Records 4 to 6 are missing, made between 2:05 PM and 2:10 PM.',
        ]);
    });

    it('f013 AS5-6 says nothing when none is missing', () => {
        expect(show([])).toEqual([]);
    });
});

describe('contact', () => {
    beforeEach(() => vi.setSystemTime(at('18:00')));
    afterEach(() => vi.useRealTimers());

    const open = (more: Partial<PhoneRow>) => {
        render(<Page phones={[phone([], more)]} />);

        return document.body.textContent!.replaceAll(/\s+/g, ' ');
    };

    it('f013 AS6-1 says that a tablet is online, or since when it is not and what waits on it', () => {
        expect(open({ online: true, last_seen_ms: at('17:59') })).toContain(
            'Online',
        );
        cleanup();
        const away = open({ last_seen_ms: at('14:05'), waiting: 3 });
        expect(away).toContain('Last online 2:05 PM · 3 waiting');
    });

    it('f013 AS6-1 lists the last times it was offline, and the records with an uncertain time', () => {
        const page = open({
            offline: [{ from_ms: at('14:05'), to_ms: at('16:40') }],
            uncertain: 2,
        });
        expect(page).toContain('2 records have a time that is not certain');
        fireEvent.click(
            screen.getByRole('button', { name: 'Times offline (1)' }),
        );
        const list = screen.getByRole('list', { name: 'Times offline' });
        expect(list.textContent?.replaceAll(/\s+/g, ' ')).toBe(
            '2:05 PM to 4:40 PM',
        );
    });
});

describe('updates', () => {
    const first = /Update the server first, then the devices\./;

    it('f031 AS3-1 shows the version of each device and which one can update', () => {
        render(
            <Page
                phones={[
                    phone([], {
                        id: 'p1',
                        name: 'Counter',
                        app_name: '14',
                        update_ready: true,
                    }),
                    phone([], { id: 'p2', name: 'Back', app_name: '0.4.0' }),
                    phone([], { id: 'p3', name: 'New' }),
                ]}
            />,
        );

        expect(
            screen.getAllByText(/^App /).map((badge) => badge.textContent),
        ).toEqual(['App 14', 'App 0.4.0']);
        expect(
            screen.getByText('Update ready').parentElement!.textContent,
        ).toContain('Counter');
    });

    it('f031 AS3-2 names a newer release and says what comes first', () => {
        render(<Page phones={[]} newest="0.5.0" />);

        expect(screen.getByRole('status').textContent).toMatch(
            /^Wattlark 0\.5\.0 is out\. Update the server first, then the devices\./,
        );
    });

    it('f031 AS3-3 says nothing without a newer release', () => {
        render(<Page phones={[phone([], { update_ready: true })]} />);

        expect(screen.queryByText(first)).toBeNull();
        expect(screen.getByText('Update ready')).toBeTruthy();
    });
});
