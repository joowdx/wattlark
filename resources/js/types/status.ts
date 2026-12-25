// The props of the Status page (src/http/resources/status_pages.rs), also read by a machine's page.

import type { LiveReading } from '@/hooks/useLiveShop';
import type { Cycle, MachineLoad, MachineStatus } from '@/types';

export type StatusReading = Required<
    Pick<
        LiveReading,
        'ts_ms' | 'power_w' | 'voltage_v' | 'current_a' | 'relay_on'
    >
>;

/** One channel of a meter, with what is told of the whole meter. */
export type StatusMeter = {
    /** The meter's. */
    id: string;
    channel_id: string;
    /** The channel's number, from 1. */
    channel: number;
    /** How many the meter has. */
    channels: number;
    mac: string;
    maker: string;
    model: string;
    kind: string;
    name: string | null;
    ip: string | null;
    enabled: boolean;
    /** The account it signs in with, if any. */
    account: { id: string; login: string } | null;
    state: string;
    gap_cause: string | null;
    since_ms: number;
    last_reading: StatusReading | null;
    /** The last minute's stored watts, one a second, oldest first. */
    strip: (number | null)[];
};

export type StatusMachine = {
    id: string;
    name: string;
    kind: string;
    meter: StatusMeter | null;
    /** The open cycle and today's count (spec 002). */
    cycle: Cycle | null;
    cycles_today: number;
    /** The machine's one status (spec 009). */
    status: MachineStatus;
    /** The orders in it (014); null when it is empty. */
    load: MachineLoad | null;
};
