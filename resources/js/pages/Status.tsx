import { usePage } from '@inertiajs/react';
import { useMemo, useState } from 'react';
import type { ReactNode } from 'react';
import Empty from '@/components/Empty';
import FitMeter from '@/components/FitMeter';
import type { Fitting } from '@/components/FitMeter';
import MachineCard from '@/components/MachineCard';
import PageHeader from '@/components/PageHeader';
import Problems from '@/components/Problems';
import SectionHeading from '@/components/SectionHeading';
import MetersWithoutMachine from '@/components/MetersWithoutMachine';
import { useLiveShop, useQueueNews } from '@/hooks/useLiveShop';
import type { ChannelLive, MachineLive } from '@/hooks/useLiveShop';
import { useStrip } from '@/hooks/useStrip';
import { needsLook } from '@/lib/fixes';
import { statusText, useLabels } from '@/lib/labels';
import { machineReadings } from '@/lib/routes';
import { addMeterUrl } from '@/lib/setup';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';
import type { StatusMeter, StatusMachine } from '@/types/status';

/**
 * Every machine as it is now, what needs a look with what to do about it, and the meters on no
 * machine (005 AS2-1 to AS2-5, 019 US4).
 */
export default function Status({
    machines,
    unassigned,
    server_now_ms,
    threshold_ms,
}: {
    machines: StatusMachine[];
    /** Every channel without a machine, also of a meter that has one on another channel. */
    unassigned: StatusMeter[];
    server_now_ms: number;
    threshold_ms: number;
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const labels = useLabels();
    const shopId = currentShop!.id;
    const tz = currentShop!.time_zone;
    const [fitting, setFitting] = useState<Fitting | null>(null);

    useQueueNews(['machines', 'unassigned']);

    const fitted = useMemo(
        () => machines.flatMap((m) => (m.meter ? [m.meter] : [])),
        [machines],
    );
    const initial = useMemo(() => {
        const statusOf = new Map(
            machines.flatMap((m) =>
                m.meter ? [[m.meter.channel_id, m.status]] : [],
            ),
        );

        return Object.fromEntries(
            [...fitted, ...unassigned].map((d): [string, ChannelLive] => [
                d.channel_id,
                {
                    state: {
                        state: d.state,
                        gap_cause: d.gap_cause,
                        since_ms: d.since_ms,
                        status: statusOf.get(d.channel_id),
                    },
                    reading: d.last_reading ?? undefined,
                },
            ]),
        );
    }, [machines, fitted, unassigned]);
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

    /** The live view of a channel: its state and status, and its reading unless old or not recording. */
    const view = (d: StatusMeter) => {
        const l = live.channel(d.channel_id);
        const now = d.enabled ? (l.state ?? d) : { ...d, state: 'disabled' };
        const state = now.state;
        const reading = l.reading;
        const shown =
            reading &&
            state !== 'gap' &&
            state !== 'disabled' &&
            !live.isStale(d.channel_id)
                ? reading
                : null;

        return {
            state,
            gap_cause: now.gap_cause,
            since_ms: now.since_ms,
            status: l.state?.status ?? null,
            reading: shown,
            ageMs: shown ? live.ageMs(d.channel_id) : null,
        };
    };
    const strip = useStrip(
        fitted.map((d) => d.channel_id),
        (id) => {
            const d = fitted.find((x) => x.channel_id === id);

            return d ? (view(d).reading?.power_w ?? null) : null;
        },
        (id) => fitted.find((d) => d.channel_id === id)?.strip ?? [],
    );

    const now = machines.map((m) => ({
        ...m,
        status: (m.meter && view(m.meter).status) || m.status,
        cycles_today: live.machine(m.id).cycles_today,
    }));
    const free = unassigned.map((d) => ({ ...d, ...view(d) }));
    const spare = free.filter((d) => !fitted.some((f) => f.id === d.id));
    /** A meter with several machines is where the first of them is. */
    const anchorOf = ({ id, meter }: StatusMachine) =>
        meter && machines.find((m) => m.meter?.id === meter.id)?.id === id
            ? `meter-${meter.id}`
            : `machine-${id}`;
    const groups = {
        running: now.filter((m) => m.status.code === 'running'),
        ready: now.filter(
            (m) => m.status.code !== 'running' && !needsLook(m.status),
        ),
        look: now.filter((m) => needsLook(m.status)),
    };
    const moved = useMoved(groups);

    const card = (m: (typeof now)[number]) => {
        const v = m.meter ? view(m.meter) : null;

        return (
            <MachineCard
                key={m.id}
                id={anchorOf(m)}
                name={m.name}
                kind={m.kind}
                href={machineReadings.index.url(shopId, m.id)}
                status={m.status}
                state={v?.state}
                watts={v?.reading?.power_w ?? null}
                volts={v?.reading?.voltage_v}
                amps={v?.reading?.current_a}
                ageMs={v?.ageMs}
                nowMs={live.now}
                tz={tz}
                strip={m.meter ? strip(m.meter.channel_id) : []}
                cyclesToday={m.cycles_today}
                load={m.load}
            />
        );
    };
    const count = groups.running.length;
    const ready = groups.ready.length;
    const look = groups.look.length;

    return (
        <>
            <PageHeader
                label="Status"
                title={count === 0 ? 'Nothing is running' : `${count} running`}
            >
                {ready > 0 && `${ready} ready`}
                {ready > 0 && look > 0 && ' · '}
                {look > 0 && (
                    <a
                        href="#look-heading"
                        className="-my-2.5 inline-flex min-h-11 items-center underline underline-offset-4"
                    >
                        {look} {look === 1 ? 'needs' : 'need'} a look
                    </a>
                )}
            </PageHeader>
            <p data-moved aria-live="polite" className="sr-only">
                {moved
                    .map((m) => `${m.name}: ${statusText(labels, m.code)}`)
                    .join('. ')}
            </p>

            {machines.length === 0 && unassigned.length === 0 && (
                <Empty
                    action={{
                        href: addMeterUrl(shopId),
                        label: 'Add a meter',
                    }}
                >
                    No machines yet. Add the shop&rsquo;s meters to start
                    recording.
                </Empty>
            )}

            {count > 0 && (
                <Section id="running" title="Running">
                    <div className={cn('grid', LARGE)}>
                        {groups.running.map(card)}
                    </div>
                </Section>
            )}
            {ready > 0 && (
                <Section id="ready" title="Ready">
                    <div className={cn('grid', SMALL)}>
                        {groups.ready.map(card)}
                    </div>
                </Section>
            )}
            {look > 0 && (
                <Section
                    id="look"
                    title="Needs a look"
                    note="Nothing is recorded for these until they are fixed."
                >
                    <Problems
                        machines={groups.look}
                        anchorOf={anchorOf}
                        nowMs={live.now}
                        tz={tz}
                        onFit={
                            free.length > 0
                                ? (m) => setFitting({ machineId: m.id })
                                : undefined
                        }
                    />
                </Section>
            )}
            {spare.length > 0 && (
                <Section
                    id="unassigned"
                    title="Meters without a machine"
                    note="No cycles are counted for a meter until it is on a machine."
                >
                    <MetersWithoutMachine
                        channels={spare}
                        nowMs={live.now}
                        tz={tz}
                        onFit={
                            machines.length > 0
                                ? (p) => setFitting({ channelId: p.channel_id })
                                : undefined
                        }
                    />
                </Section>
            )}
            {fitting && machines.length > 0 && (
                <FitMeter
                    from={fitting}
                    channels={free}
                    machines={now}
                    onClose={() => setFitting(null)}
                />
            )}
        </>
    );
}

Status.layout = { title: 'Status', section: 'status', tint: '#27479C' };

const LARGE =
    'grid-cols-[repeat(auto-fit,minmax(min(300px,100%),1fr))] gap-4 phone:gap-2.5';
const SMALL =
    'grid-cols-[repeat(auto-fill,minmax(168px,1fr))] gap-2 -mx-3 phone:-mx-2.5 phone:grid-cols-[repeat(auto-fill,minmax(140px,1fr))]';

function Section({
    id,
    title,
    note,
    children,
}: {
    id: string;
    title: string;
    note?: string;
    children: ReactNode;
}) {
    return (
        <section
            aria-labelledby={`${id}-heading`}
            className="mt-2 flex flex-col gap-3"
        >
            <SectionHeading id={`${id}-heading`} note={note}>
                {title}
            </SectionHeading>
            {children}
        </section>
    );
}

/**
 * The machines that last went from one group to another, or from one problem to another. Such a
 * card or row is a new element, so the live region inside it says nothing; this gives the page
 * what to say instead (009 FR-011).
 */
function useMoved(groups: Record<string, StatusMachine[]>) {
    const place = Object.fromEntries(
        Object.entries(groups).flatMap(([group, machines]) =>
            machines.map((m) => [
                m.id,
                needsLook(m.status) ? m.status.code : group,
            ]),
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
