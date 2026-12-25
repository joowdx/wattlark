import type { MachineLoad, MachineStatus } from '@/types';

export type Machine = {
    id: string;
    name: string;
    kind: 'washer' | 'dryer';
    status: MachineStatus;
    watts: number | null;
    cycles: number;
    load?: MachineLoad;
};
export type Plug = { mac: string; model: string; ip: string; watts: number | null; sinceMs: number };

export const TZ = 'Asia/Manila';
export const NOW = Date.parse('2026-12-25T09:12:40+08:00');
const at = (time: string) => Date.parse(`2026-12-25T${time}:00+08:00`);

const LOST = at('08:41');
const CUT: MachineStatus['cycle'] = {
    status: 'in_progress',
    incomplete_reason: null,
    spans_gap: false,
    boundary_uncertain: false,
    profile_not_validated: false,
};
const load = (number: string): MachineLoad => ({ orders: [{ id: number, number, name: null }], again: false }) as unknown as MachineLoad;

const day: Machine[] = [
    { id: 'w1', name: 'Washer 1', kind: 'washer', status: { code: 'running', since_ms: at('08:30'), cycle: { ...CUT, spans_gap: true, profile_not_validated: true } }, watts: 512, cycles: 4, load: load('0142') },
    { id: 'd1', name: 'Dryer 1', kind: 'dryer', status: { code: 'running', since_ms: at('08:54'), cycle: { ...CUT, profile_not_validated: true } }, watts: 798, cycles: 3 },
    { id: 'w2', name: 'Washer 2', kind: 'washer', status: { code: 'finished', since_ms: at('09:07') }, watts: 2, cycles: 3 },
    { id: 'w4', name: 'Washer 4', kind: 'washer', status: { code: 'idle', since_ms: at('07:50') }, watts: 1, cycles: 1 },
    { id: 'd3', name: 'Dryer 3', kind: 'dryer', status: { code: 'idle', since_ms: at('08:12') }, watts: 1, cycles: 2 },
    {
        id: 'w3',
        name: 'Washer 3',
        kind: 'washer',
        status: { code: 'offline', since_ms: LOST, cause: 'plug_unreachable', cycle: CUT, next: { text: 'Check the plug has power, then scan for its address.', href: '#scan' } },
        watts: null,
        cycles: 2,
        load: load('0145'),
    },
    { id: 'd2', name: 'Dryer 2', kind: 'dryer', status: { code: 'no_plug', since_ms: at('07:00'), next: { text: 'Fit a plug', href: '#machines' } }, watts: null, cycles: 0 },
];
const SPARES: Plug[] = [
    { mac: 'AA:BB:CC:DD:EE:05', model: 'P110M', ip: '192.168.1.25', watts: 186, sinceMs: at('08:55') },
    { mac: 'AA:BB:CC:DD:EE:06', model: 'P110', ip: '192.168.1.26', watts: null, sinceMs: Date.parse('2026-12-20T16:05:00+08:00') },
];

/** Every machine with a plug stopped being read for one reason; a cycle was cut where one ran. */
const lost = (status: Partial<MachineStatus>): Machine[] =>
    day
        .filter((m) => m.status.code !== 'no_plug')
        .map((m) => ({
            ...m,
            watts: null,
            status: { code: 'offline', since_ms: LOST, ...(m.status.code === 'running' && { cycle: CUT }), ...status },
        }));

export const SHOPS: Record<string, { label: string; machines: Machine[]; plugs: Plug[]; banner?: string }> = {
    day: { label: 'Some need a look', machines: day, plugs: SPARES },
    well: { label: 'All is well', machines: day.filter((m) => m.watts !== null), plugs: [] },
    password: {
        label: 'Password refused',
        machines: lost({ cause: 'auth_failed', next: { text: 'Re-enter the account password.', href: '#account' } }),
        plugs: [],
        banner: 'The plugs refused the password of account liza@example.com, so its plugs are not recording.',
    },
    router: { label: 'Router is off', machines: lost({ code: 'no_reading', cause: 'router_unreachable', cycle: undefined }), plugs: [] },
};

/** The last minute: steady with a little noise, the same at every visit. */
export const strip = (watts: number | null) =>
    watts === null ? [] : Array.from({ length: 60 }, (_, i) => watts * (1 + 0.12 * Math.sin(i * 1.7) * Math.cos(i / 5)));
