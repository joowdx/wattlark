import { describe, expect, it } from 'vitest';
import {
    durationText,
    spanText,
    fmtInZone,
    localDate,
    localDateTime,
    localDateRangeMs,
    localMidnightMs,
    timeOfDay,
    zone,
} from '@/lib/time';

// Shop times (005 research R10, FR-010/FR-014).

describe('time', () => {
    it('formats in the shop zone with its abbreviation', () => {
        // 2026-01-15 00:00:00 UTC
        const ms = 1_768_435_200_000;
        expect(fmtInZone(ms, zone('Asia/Manila'))).toBe(
            '2026-01-15 8:00:00 AM PST',
        );
        expect(fmtInZone(ms, zone('America/New_York'))).toBe(
            '2026-01-14 7:00:00 PM EST',
        );
        expect(fmtInZone(ms, zone('Nowhere/Else'))).toBe(
            '2026-01-15 12:00:00 AM UTC',
        );
    });

    it('labels daylight time and zones without a letter abbreviation as tzdb does', () => {
        // 2026-07-01 12:00:00 UTC
        const ms = 1_782_907_200_000;
        expect(fmtInZone(ms, zone('America/New_York'))).toBe(
            '2026-07-01 8:00:00 AM EDT',
        );
        expect(fmtInZone(ms, zone('Asia/Dubai'))).toBe(
            '2026-07-01 4:00:00 PM +04',
        );
        expect(fmtInZone(ms, zone('Asia/Kathmandu'))).toBe(
            '2026-07-01 5:45:00 PM +0545',
        );
    });

    it('shows a dash for an instant that is not a time', () => {
        expect(fmtInZone(Number.NaN, zone('UTC'))).toBe('—');
        expect(fmtInZone(9e15, zone('UTC'))).toBe('—');
    });

    it('reads times of day on a 12-hour clock', () => {
        const tz = zone('Asia/Manila');
        // 2026-12-05 09:08:40 UTC is 17:08:40 in Manila.
        const ms = Date.UTC(2026, 11, 5, 9, 8, 40);
        expect(timeOfDay(ms, tz)).toBe('5:08:40 PM');
        expect(timeOfDay(ms, tz, false)).toBe('5:08 PM');
        expect(timeOfDay(Date.UTC(2026, 11, 4, 16, 0, 5), tz)).toBe(
            '12:00:05 AM',
        );
        expect(timeOfDay(Date.UTC(2026, 11, 5, 4, 30), tz, false)).toBe(
            '12:30 PM',
        );
    });

    it('durations read as words', () => {
        expect(durationText(45_000)).toBe('45 s');
        expect(durationText(725_000)).toBe('12 min 5 s');
        expect(durationText(12_000_000)).toBe('3 h 20 min');
        expect(durationText(187_200_000)).toBe('2 d 4 h');
        expect(durationText(-5)).toBe('0 s');
    });

    it('a window length is said in whole hours and minutes', () => {
        expect(spanText(43_200_000)).toBe('12 hours');
        expect(spanText(3_600_000)).toBe('1 hour');
        expect(spanText(5_400_000)).toBe('1 hour 30 minutes');
        expect(spanText(487_000)).toBe('8 minutes');
        expect(spanText(60_000)).toBe('1 minute');
    });

    it('date range is local midnight to next midnight', () => {
        const tz = zone('Asia/Manila');
        const [f, t] = localDateRangeMs('2026-01-15', '2026-01-15', tz);
        expect(f).toBe(1_768_406_400_000); // 2026-01-14 16:00 UTC
        expect(t).toBe(1_768_406_400_000 + 86_400_000);
        expect(localDateRangeMs(null, null, tz)).toEqual([null, null]);
    });

    it('dst midnights resolve to the earliest valid instant', () => {
        // America/Havana: clocks go back from 01:00 to 00:00 on 2026-11-01 (00:00 happens
        // twice) and forward from 00:00 to 01:00 on 2026-03-08 (00:00 does not exist).
        const tz = zone('America/Havana');
        const back = localMidnightMs('2026-11-01', tz);
        // The earlier 00:00 is still daylight time, -04:00.
        expect(new Date(back).toISOString()).toBe('2026-11-01T04:00:00.000Z');

        const fwd = localMidnightMs('2026-03-08', tz);
        expect(fmtInZone(fwd, tz)).toBe('2026-03-08 1:00:00 AM CDT');
    });

    it('gives the local date of an instant for re-filling date inputs', () => {
        const tz = zone('Asia/Manila');
        expect(localDate(1_768_406_400_000, tz)).toBe('2026-01-15');
        expect(localDate(1_768_406_400_000 - 1, tz)).toBe('2026-01-14');
        expect(localDate(Number.NaN, tz)).toBeNull();
    });

    it('gives the local date and time of an instant for date-time inputs', () => {
        const tz = zone('Asia/Manila');
        expect(localDateTime(1_768_406_400_000 + 61_000, tz)).toBe(
            '2026-01-15T00:01:01',
        );
        expect(localDateTime(Number.NaN, tz)).toBe('');
    });
});
