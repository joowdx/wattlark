import abbreviations from './zoneAbbreviations.json';

// Times on screen are in the shop's zone, labelled with it (005 research R10, FR-010, FR-014).
// Props carry UTC milliseconds; dates are
// `YYYY-MM-DD` strings, as date inputs give them.

const MINUTE = 60_000;
const DAY = 86_400_000;

type Parts = {
    year: number;
    month: number;
    day: number;
    hour: number;
    minute: number;
    second: number;
};

const formatters = new Map<string, Intl.DateTimeFormat>();

function formatter(tz: string): Intl.DateTimeFormat {
    let f = formatters.get(tz);

    if (!f) {
        f = new Intl.DateTimeFormat('en-US', {
            timeZone: tz,
            year: 'numeric',
            month: '2-digit',
            day: '2-digit',
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit',
            hourCycle: 'h23',
        });
        formatters.set(tz, f);
    }

    return f;
}

function valid(ms: number): boolean {
    return Number.isFinite(ms) && Math.abs(ms) <= 8.64e15;
}

/** The wall-clock fields of `ms` in `tz`. */
function partsIn(ms: number, tz: string): Parts {
    const p: Record<string, number> = {};

    for (const { type, value } of formatter(tz).formatToParts(ms)) {
        if (type !== 'literal') {
            p[type] = Number(value);
        }
    }

    return {
        year: p.year,
        month: p.month,
        day: p.day,
        hour: p.hour,
        minute: p.minute,
        second: p.second,
    };
}

/** The wall-clock fields read as if they were UTC. */
function naive(p: Parts): number {
    return Date.UTC(p.year, p.month - 1, p.day, p.hour, p.minute, p.second);
}

/** The zone's UTC offset at `ms`, in minutes east. */
function offsetMinutes(ms: number, tz: string): number {
    const whole = ms - (((ms % 1000) + 1000) % 1000);

    return Math.round((naive(partsIn(whole, tz)) - whole) / MINUTE);
}

/** tzdb's abbreviation: letters when it has them, else the offset (`+04`, `+0545`). */
function abbreviation(ms: number, tz: string): string {
    const offset = offsetMinutes(ms, tz);
    const table = (abbreviations as Record<string, Record<string, string>>)[tz];
    const letters = table?.[String(offset)];

    if (letters) {
        return letters;
    }

    const sign = offset < 0 ? '-' : '+';
    const h = String(Math.floor(Math.abs(offset) / 60)).padStart(2, '0');
    const m = Math.abs(offset) % 60;

    return m === 0 ? `${sign}${h}` : `${sign}${h}${String(m).padStart(2, '0')}`;
}

function two(n: number): string {
    return String(n).padStart(2, '0');
}

/** `5:08:40 PM`, or `5:08 PM` without seconds: the 12-hour clock the shop reads. */
function clockText(p: Parts, seconds = true): string {
    const hour = p.hour % 12 === 0 ? 12 : p.hour % 12;
    const hm = `${hour}:${two(p.minute)}`;

    return `${seconds ? `${hm}:${two(p.second)}` : hm} ${p.hour < 12 ? 'AM' : 'PM'}`;
}

function dateText(p: Parts): string {
    return `${String(p.year).padStart(4, '0')}-${two(p.month)}-${two(p.day)}`;
}

/** The shop's zone; an unknown name (never stored by the API) falls back to UTC. */
export function zone(name: string): string {
    try {
        formatter(name);

        return name;
    } catch {
        return 'UTC';
    }
}

/** `2026-11-27 2:03:05 PM PST`, or `—` for a value that is not an instant. */
export function fmtInZone(ms: number, tz: string): string {
    if (!valid(ms)) {
        return '—';
    }

    const p = partsIn(ms, tz);

    return `${dateText(p)} ${clockText(p)} ${abbreviation(ms, tz)}`;
}

/** `2:07:32 PM` (or `2:07 PM` without seconds) in the zone, or `—` for a value that is not an instant. */
export function timeOfDay(ms: number, tz: string, seconds = true): string {
    if (!valid(ms)) {
        return '—';
    }

    return clockText(partsIn(ms, tz), seconds);
}

/** `Dec 3` in the zone, for a time that is not today. */
export function dayText(ms: number, tz: string): string {
    return new Intl.DateTimeFormat('en-US', {
        month: 'short',
        day: 'numeric',
        timeZone: tz,
    }).format(ms);
}

/** `24 January` in the zone. */
export function longDayText(ms: number, tz: string): string {
    return new Intl.DateTimeFormat('en-GB', {
        day: 'numeric',
        month: 'long',
        timeZone: tz,
    }).format(ms);
}

/** `Sunday, December 27` in the zone. */
export function weekdayText(ms: number, tz: string): string {
    return new Intl.DateTimeFormat('en-US', {
        weekday: 'long',
        month: 'long',
        day: 'numeric',
        timeZone: tz,
    }).format(ms);
}

/** The heading of a day in a list: `Today, Sunday, December 27`. */
export function dayHeading(ms: number, tz: string, nowMs: number): string {
    const day = localDate(ms, tz);
    const today = localDate(nowMs, tz);
    const yesterday = localDate(localMidnightMs(today ?? '', tz) - 1, tz);
    const near =
        day === today ? 'Today, ' : day === yesterday ? 'Yesterday, ' : '';
    const year = day?.slice(0, 4);

    return `${near}${weekdayText(ms, tz)}${year === today?.slice(0, 4) ? '' : `, ${year}`}`;
}

/** `3:05 PM` in the zone, with its day when that is not the day of `besideMs`. */
export function timeBeside(ms: number, besideMs: number, tz: string): string {
    const day =
        localDate(ms, tz) === localDate(besideMs, tz)
            ? ''
            : `${dayText(ms, tz)}, `;

    return `${day}${timeOfDay(ms, tz, false)}`;
}

/** A record arrived late when it took longer than a minute (013 data-model.md "Late"). */
export const isLate = (ms: number, arrivedMs: number) =>
    arrivedMs - ms > MINUTE;

/** `25 Dec 2026` in the zone. */
export function shortDateText(ms: number, tz: string): string {
    return new Intl.DateTimeFormat('en-GB', {
        day: 'numeric',
        month: 'short',
        year: 'numeric',
        timeZone: tz,
    }).format(ms);
}

/** `45 s`, `12 min 5 s`, `3 h 20 min`, `2 d 4 h`. */
export function durationText(ms: number): string {
    const s = Math.floor(Math.max(0, ms) / 1000);
    const d = Math.floor(s / 86_400);
    const h = Math.floor(s / 3600) % 24;
    const m = Math.floor(s / 60) % 60;
    const sec = s % 60;

    if (d > 0) {
        return `${d} d ${h} h`;
    }

    if (h > 0) {
        return `${h} h ${m} min`;
    }

    if (m > 0) {
        return `${m} min ${sec} s`;
    }

    return `${sec} s`;
}

/** Whole minutes, for a wait nobody counts in seconds: `0 min`, `12 min`, `3 h 20 min`, `2 d 4 h`. */
export function shortSpanText(ms: number): string {
    return ms < 60_000 ? '0 min' : durationText(ms).replace(/ \d+ s$/, '');
}

/** A window's length to the nearest minute: `12 hours`, `1 hour 30 minutes`, `8 minutes`. */
export function spanText(ms: number): string {
    const total = Math.round(Math.max(0, ms) / 60_000);
    const unit = (n: number, word: string) =>
        n === 0 ? null : `${n} ${word}${n === 1 ? '' : 's'}`;
    const parts = [
        unit(Math.floor(total / 60), 'hour'),
        unit(total % 60, 'minute'),
    ];

    return parts.filter(Boolean).join(' ') || '0 minutes';
}

function parseDate(date: string): number | null {
    const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);

    if (!m) {
        return null;
    }

    const ms = Date.UTC(Number(m[1]), Number(m[2]) - 1, Number(m[3]));

    return dateText(partsIn(ms, 'UTC')) === date ? ms : null;
}

/** The earliest instant whose wall clock in `tz` reads `local` (naive ms), or null in a gap. */
function earliestAt(local: number, tz: string): number | null {
    // The offset in force just before and just after `local` covers both sides of a change.
    const offsets = new Set([
        offsetMinutes(local - DAY, tz),
        offsetMinutes(local + DAY, tz),
        offsetMinutes(local, tz),
    ]);
    let best: number | null = null;

    for (const o of offsets) {
        const t = local - o * MINUTE;

        if (naive(partsIn(t, tz)) === local && (best === null || t < best)) {
            best = t;
        }
    }

    return best;
}

/**
 * The first instant of `date` in `tz`. A midnight that falls twice resolves to the earlier
 * instant; one skipped by a DST change resolves to the first valid local time after it.
 */
export function localMidnightMs(date: string, tz: string): number {
    const midnight = parseDate(date);

    if (midnight === null) {
        return Number.NaN;
    }

    for (let i = 0; i < 4 * 60; i++) {
        const t = earliestAt(midnight + i * MINUTE, tz);

        if (t !== null) {
            return t;
        }
    }

    // No zone skips four hours; fall back to UTC midnight.
    return midnight;
}

/** `[from, to]` as local dates (both inclusive) → `[from_ms, to_ms)`. */
export function localDateRangeMs(
    from: string | null | undefined,
    to: string | null | undefined,
    tz: string,
): [number | null, number | null] {
    const next = to ? parseDate(to) : null;

    return [
        from ? localMidnightMs(from, tz) : null,
        next === null
            ? null
            : localMidnightMs(dateText(partsIn(next + DAY, 'UTC')), tz),
    ];
}

/** The local date of an instant, for re-filling date inputs. */
export function localDate(ms: number, tz: string): string | null {
    return valid(ms) ? dateText(partsIn(ms, tz)) : null;
}

/** `YYYY-MM-DDTHH:MM:SS` in `tz`, for re-filling date-time inputs; blank when not an instant. */
export function localDateTime(ms: number, tz: string): string {
    if (!valid(ms)) {
        return '';
    }

    const p = partsIn(ms, tz);

    return `${dateText(p)}T${two(p.hour)}:${two(p.minute)}:${two(p.second)}`;
}
