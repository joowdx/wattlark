import { Link, usePage } from '@inertiajs/react';
import { useMemo } from 'react';
import ConnectionBanner from '@/components/ConnectionBanner';
import Heading from '@/components/Heading';
import MachineCard from '@/components/MachineCard';
import { useLiveShop } from '@/hooks/useLiveShop';
import type { DeviceLive, LiveReading, MachineLive } from '@/hooks/useLiveShop';
import { useStrip } from '@/hooks/useStrip';
import AppLayout from '@/layouts/AppLayout';
import { machineReadings, plugs } from '@/lib/routes';
import type { Cycle, MachineStatus, SharedProps } from '@/types';

type Reading = Required<Omit<LiveReading, 'device_id' | 'machine_id'>>;

export type StatusDevice = {
    id: string;
    mac: string;
    model: string | null;
    ip: string | null;
    enabled: boolean;
    state: string;
    gap_cause: string | null;
    since_ms: number;
    last_reading: Reading | null;
    /** The last minute's stored watts, one a second, oldest first. */
    strip: (number | null)[];
};

export type StatusMachine = {
    id: string;
    name: string;
    kind: string;
    device: StatusDevice | null;
    /** The open cycle and today's count (spec 002). */
    cycle: Cycle | null;
    cycles_today: number;
    /** The machine's one status (spec 009). */
    status: MachineStatus;
};

/** Every machine as it is now, then the plugs on no machine (005 AS2-1 to AS2-5). */
export default function Status({
    machines,
    unassigned,
    server_now_ms,
    threshold_ms,
}: {
    machines: StatusMachine[];
    unassigned: StatusDevice[];
    server_now_ms: number;
    threshold_ms: number;
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const shopId = currentShop!.id;
    const tz = currentShop!.time_zone;

    const devices = useMemo(
        () => [
            ...machines.flatMap((m) => (m.device ? [m.device] : [])),
            ...unassigned,
        ],
        [machines, unassigned],
    );
    const initial = useMemo(() => {
        const statusOf = new Map(
            machines.flatMap((m) =>
                m.device ? [[m.device.id, m.status]] : [],
            ),
        );

        return Object.fromEntries(
            devices.map((d): [string, DeviceLive] => [
                d.id,
                {
                    state: {
                        state: d.state,
                        gap_cause: d.gap_cause,
                        since_ms: d.since_ms,
                        status: statusOf.get(d.id),
                    },
                    reading: d.last_reading ?? undefined,
                },
            ]),
        );
    }, [machines, devices]);
    const initialMachines = useMemo(
        () =>
            Object.fromEntries(
                machines.map((m): [string, MachineLive] => [
                    m.id,
                    { cycle: m.cycle, cycles_today: m.cycles_today },
                ]),
            ),
        [machines],
    );
    const live = useLiveShop(shopId, {
        serverNowMs: server_now_ms,
        thresholdMs: threshold_ms,
        initial,
        initialMachines,
    });

    /** The live view of a plug: its state and status, and its reading unless old or not recording. */
    const view = (d: StatusDevice) => {
        const l = live.device(d.id);
        const state = d.enabled ? (l.state?.state ?? d.state) : 'disabled';
        const reading = l.reading;
        const shown =
            reading &&
            state !== 'gap' &&
            state !== 'disabled' &&
            !live.isStale(d.id)
                ? reading
                : null;

        return {
            state,
            status: l.state?.status ?? null,
            reading: shown,
            ageMs: shown ? live.ageMs(d.id) : null,
        };
    };
    const strip = useStrip(
        devices.map((d) => d.id),
        (id) => {
            const d = devices.find((x) => x.id === id);

            return d ? (view(d).reading?.power_w ?? null) : null;
        },
        (id) => devices.find((d) => d.id === id)?.strip ?? [],
    );

    const codes = machines.map(
        (m) => (m.device && view(m.device).status?.code) || m.status.code,
    );
    const running = codes.filter((c) => c === 'running').length;
    const offline = codes.filter((c) => c === 'offline').length;

    const card = (
        d: StatusDevice,
        name: string,
        key: string,
        href?: string,
        machineId?: string,
    ) => {
        const v = view(d);
        const m = machineId ? live.machine(machineId) : null;

        return (
            <MachineCard
                key={key}
                id={`device-${d.id}`}
                name={name}
                href={href}
                status={machineId ? v.status : null}
                state={v.state}
                watts={v.reading?.power_w ?? null}
                volts={v.reading?.voltage_v}
                amps={v.reading?.current_a}
                ageMs={v.ageMs}
                nowMs={live.now}
                tz={tz}
                strip={strip(d.id)}
                cyclesToday={m?.cycles_today}
            />
        );
    };

    return (
        <AppLayout title="Status" section="status">
            <div className="space-y-3">
                <Heading
                    title="Status"
                    description={
                        <>
                            <strong className="font-medium text-foreground">
                                {running} running
                            </strong>
                            {offline > 0 && `, ${offline} offline`}
                        </>
                    }
                />
                <ConnectionBanner connected={live.connected} />
            </div>

            {machines.length === 0 && unassigned.length === 0 ? (
                <p className="rounded-xl border border-dashed p-6 text-sm text-muted-foreground">
                    No machines yet.{' '}
                    <Link
                        href={plugs.index.url(shopId)}
                        className="font-medium text-foreground underline underline-offset-4"
                    >
                        Add the shop&rsquo;s plugs
                    </Link>{' '}
                    to start recording.
                </p>
            ) : (
                <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
                    {machines.map((m) =>
                        m.device ? (
                            card(
                                m.device,
                                m.name,
                                `m${m.id}`,
                                machineReadings.index.url(shopId, m.id),
                                m.id,
                            )
                        ) : (
                            <MachineCard
                                key={`m${m.id}`}
                                id={`machine-${m.id}`}
                                name={m.name}
                                href={machineReadings.index.url(shopId, m.id)}
                                status={m.status}
                                state="unassigned"
                                watts={null}
                                cyclesToday={live.machine(m.id).cycles_today}
                                nowMs={live.now}
                                tz={tz}
                                strip={[]}
                            />
                        ),
                    )}
                </div>
            )}

            {unassigned.length > 0 && (
                <section
                    aria-labelledby="unassigned-heading"
                    className="mt-4 space-y-4"
                >
                    <Heading
                        variant="small"
                        id="unassigned-heading"
                        title="Unassigned plugs"
                        description="Plugs on no machine."
                    />
                    <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
                        {unassigned.map((d) =>
                            card(
                                d,
                                [d.mac, d.ip].filter(Boolean).join(' · '),
                                `d${d.id}`,
                            ),
                        )}
                    </div>
                </section>
            )}
        </AppLayout>
    );
}
