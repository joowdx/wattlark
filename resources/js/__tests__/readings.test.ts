import { describe, expect, it } from 'vitest';
import { runs, scaleTop, wattsText } from '@/components/PowerChart';
import { energyWh } from '@/pages/MachineReadings';

const row = (ts_ms: number, power_w: number) => ({
    ts_ms,
    power_w,
    voltage_v: null,
    current_a: null,
    relay_on: true,
});

describe('power chart', () => {
    it('scales to four even steps above the peak', () => {
        expect(scaleTop(0)).toBe(20);
        expect(scaleTop(3)).toBe(20);
        expect(scaleTop(380)).toBe(400);
        expect(scaleTop(1903)).toBe(2000);
        expect(scaleTop(2100)).toBe(4000);
    });

    it('breaks the line at a silence longer than the gap threshold', () => {
        const points = [
            row(0, 1),
            row(1000, 1),
            row(20_000, 1),
            row(21_000, 1),
        ];
        expect(runs(points, 10_000).map((r) => r.length)).toEqual([2, 2]);
        expect(runs(points, 30_000).map((r) => r.length)).toEqual([4]);
    });

    it('writes watts with a thousands separator', () => {
        expect(wattsText(1903.4)).toBe('1,903 W');
    });
});

describe('energy', () => {
    it('integrates power and skips gaps', () => {
        const hour = [row(0, 100), row(3_600_000, 100)];
        expect(energyWh(hour, 3_600_000)).toBeCloseTo(100);
        expect(energyWh(hour, 10_000)).toBe(0);
    });
});
