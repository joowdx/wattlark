import { cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Phones from '@/pages/Phones';
import type { PhoneRow } from '@/types';

// Records of a tablet that never arrived (013 AS5-6), named with when their neighbours were made.

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@/components/SetupNav', () => ({ default: () => null }));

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

const phone = (missing: PhoneRow['missing']): PhoneRow => ({
    id: 'p1',
    name: 'Counter 1',
    enrolled_ms: at('08:00'),
    last_seen_ms: null,
    app_version: null,
    revoked_ms: null,
    missing,
});

const show = (missing: PhoneRow['missing']) => {
    vi.setSystemTime(at('18:00'));
    render(<Phones phones={[phone(missing)]} fingerprint="abcd" />);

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
