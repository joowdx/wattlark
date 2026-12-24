import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test, vi } from 'vitest';
import { DayTime } from '@/components/ShopTime';

const NOW = Date.UTC(2026, 11, 24, 9, 45);

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({ props: { frame: { server_now_ms: NOW } } }),
}));

const text = (ms: number) =>
    renderToStaticMarkup(<DayTime ms={ms} tz="Asia/Manila" />).replace(
        /<[^>]+>/g,
        '',
    );

test('f011 AS4-1 a time in a list carries its day when that is not today', () => {
    expect(text(NOW - 3_600_000)).toBe('4:45 PM');
    expect(text(NOW - 30 * 3_600_000)).toBe('Dec 23, 11:45 AM');
});
