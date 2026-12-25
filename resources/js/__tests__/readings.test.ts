import { describe, expect, it } from 'vitest';
import { runs, scaleTop } from '@/components/PowerChart';
import { wattsText } from '@/lib/power';

const row = (ts_ms: number, power_w: number) => ({ ts_ms, power_w });

describe('power chart', () => {
    it('scales to four even steps above the peak', () => {
        expect(scaleTop(0)).toBe(20);
        expect(scaleTop(3)).toBe(20);
        expect(scaleTop(380)).toBe(400);
        expect(scaleTop(1903)).toBe(2000);
        expect(scaleTop(2100)).toBe(4000);
    });

    it('breaks the line exactly at the gaps the server saw', () => {
        const points = [
            row(0, 1),
            row(1000, 1),
            row(20_000, 1),
            row(21_000, 1),
        ];
        expect(runs(points, [[1000, 20_000]]).map((r) => r.length)).toEqual([
            2, 2,
        ]);
        expect(runs(points, []).map((r) => r.length)).toEqual([4]);
    });

    it('breaks between the points around a gap that decimation hid', () => {
        const points = [row(0, 1), row(30_000, 1), row(60_000, 1)];
        expect(runs(points, [[5000, 25_000]]).map((r) => r.length)).toEqual([
            1, 2,
        ]);
    });

    it('writes watts with a thousands separator', () => {
        expect(wattsText(1903.4)).toBe('1,903 W');
    });
});
