import { usePage } from '@inertiajs/react';
import { useMemo, useState } from 'react';
import type { ReactElement } from 'react';
import Empty from '@/components/Empty';
import MachineCard, { needsLook } from '@/components/MachineCard';
import PageHeader from '@/components/PageHeader';
import SectionHeading from '@/components/SectionHeading';
import { useLiveShop, useQueueNews } from '@/hooks/useLiveShop';
import type { DeviceLive, LiveReading, MachineLive } from '@/hooks/useLiveShop';
import { useStrip } from '@/hooks/useStrip';
import { statusText, useLabels } from '@/lib/labels';
import {
    machineReadings,
    machines as machineRoutes,
    plugs,
} from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { Cycle, MachineLoad, MachineStatus, SharedProps } from '@/types';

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
    /** The orders in it (014); null when it is empty. */
    load: MachineLoad | null;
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
    const labels = useLabels();
    const shopId = currentShop!.id;
    const tz = currentShop!.time_zone;

    useQueueNews(['machines']);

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

    const now = machines.map((m) => ({
        ...m,
        status: (m.device && view(m.device).status) || m.status,
    }));
    const groups = {
        running: now.filter((m) => m.status.code === 'running'),
        ready: now.filter(
            (m) => m.status.code !== 'running' && !needsLook(m.status),
        ),
        look: now.filter((m) => needsLook(m.status)),
    };
    const moved = useMoved(groups);

    const card = (m: (typeof now)[number]) => {
        const v = m.device ? view(m.device) : null;

        return (
            <MachineCard
                key={m.id}
                id={m.device ? `device-${m.device.id}` : `machine-${m.id}`}
                name={m.name}
                kind={m.kind}
                href={machineReadings.index.url(shopId, m.id)}
                status={
                    m.status.code === 'no_plug'
                        ? {
                              ...m.status,
                              next: m.status.next ?? {
                                  text: 'Fit a plug',
                                  href: machineRoutes.index.url(shopId),
                              },
                          }
                        : m.status
                }
                state={v?.state ?? 'unassigned'}
                watts={v?.reading?.power_w ?? null}
                volts={v?.reading?.voltage_v}
                amps={v?.reading?.current_a}
                ageMs={v?.ageMs}
                nowMs={live.now}
                tz={tz}
                strip={m.device ? strip(m.device.id) : []}
                cyclesToday={live.machine(m.id).cycles_today}
                load={m.load}
            />
        );
    };
    const count = groups.running.length;

    return (
        <>
            <PageHeader
                label="Status"
                title={count === 0 ? 'Nothing is running' : `${count} running`}
            >
                {[
                    groups.ready.length > 0 && `${groups.ready.length} ready`,
                    groups.look.length > 0 &&
                        `${groups.look.length} ${groups.look.length === 1 ? 'needs' : 'need'} a look`,
                ]
                    .filter(Boolean)
                    .join(' · ')}
            </PageHeader>
            <p data-moved aria-live="polite" className="sr-only">
                {moved
                    .map((m) => `${m.name}: ${statusText(labels, m.code)}`)
                    .join('. ')}
            </p>

            {machines.length === 0 && unassigned.length === 0 && (
                <Empty
                    action={{
                        href: plugs.index.url(shopId),
                        label: 'Add plugs',
                    }}
                >
                    No machines yet. Add the shop&rsquo;s plugs to start
                    recording.
                </Empty>
            )}

            <Group id="running" title="Running" className={LARGE}>
                {groups.running.map(card)}
            </Group>
            <Group id="ready" title="Ready" className={SMALL}>
                {groups.ready.map(card)}
            </Group>
            <Group id="look" title="Needs a look" className={LARGE}>
                {groups.look.map(card)}
            </Group>
            <Group
                id="unassigned"
                title="Unassigned plugs"
                note="Plugs on no machine."
                className={SMALL}
            >
                {unassigned.map((d) => {
                    const v = view(d);

                    return (
                        <MachineCard
                            key={d.id}
                            id={`device-${d.id}`}
                            name={[d.mac, d.ip].filter(Boolean).join(' · ')}
                            status={null}
                            state={v.state}
                            watts={v.reading?.power_w ?? null}
                            volts={v.reading?.voltage_v}
                            amps={v.reading?.current_a}
                            ageMs={v.ageMs}
                            nowMs={live.now}
                            tz={tz}
                            strip={strip(d.id)}
                        />
                    );
                })}
            </Group>
        </>
    );
}

Status.layout = { title: 'Status', section: 'status', tint: '#27479C' };

const LARGE =
    'grid-cols-[repeat(auto-fit,minmax(min(300px,100%),1fr))] gap-4 phone:gap-2.5';
const SMALL =
    'grid-cols-[repeat(auto-fill,minmax(168px,1fr))] gap-2 -mx-3 phone:-mx-2.5 phone:grid-cols-[repeat(auto-fill,minmax(140px,1fr))]';

/** Machines in the same way of being; nothing at all when there are none. */
function Group({
    id,
    title,
    note,
    className,
    children,
}: {
    id: string;
    title: string;
    note?: string;
    className: string;
    children: ReactElement[];
}) {
    if (children.length === 0) {
        return null;
    }

    return (
        <section
            aria-labelledby={`${id}-heading`}
            className="mt-2 flex flex-col gap-3"
        >
            <SectionHeading id={`${id}-heading`} note={note}>
                {title}
            </SectionHeading>
            <div className={cn('grid', className)}>{children}</div>
        </section>
    );
}

/**
 * The machines that last went from one group to another. Such a card is a new element, so the
 * live region inside it says nothing; this gives the page what to say instead (009 FR-011).
 */
function useMoved(groups: Record<string, StatusMachine[]>) {
    const place = Object.fromEntries(
        Object.entries(groups).flatMap(([group, machines]) =>
            machines.map((m) => [m.id, group]),
        ),
    );
    const key = JSON.stringify(place);
    const [last, setLast] = useState<{
        key: string;
        moved: { name: string; code: string }[];
    }>({ key, moved: [] });

    if (key !== last.key) {
        const before = JSON.parse(last.key) as Record<string, string>;

        setLast({
            key,
            moved: Object.values(groups)
                .flat()
                .filter((m) => before[m.id] && before[m.id] !== place[m.id])
                .map((m) => ({ name: m.name, code: m.status.code })),
        });
    }

    return last.moved;
}
