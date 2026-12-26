import { Link, router, usePage } from '@inertiajs/react';
import { useMemo } from 'react';
import CycleHistory from '@/components/CycleHistory';
import MachineOrders from '@/components/MachineOrders';
import MachineStays from '@/components/MachineStays';
import MachineStatusBadge, {
    OfflineDetail,
} from '@/components/MachineStatusBadge';
import PageHeader from '@/components/PageHeader';
import { machineColour, MachinePicture } from '@/components/Picture';
import PowerChart from '@/components/PowerChart';
import ReadingStats from '@/components/ReadingStats';
import ReadingsTable from '@/components/ReadingsTable';
import type { Row } from '@/components/ReadingsTable';
import ReadingsWindowBar from '@/components/ReadingsWindowBar';
import type { WindowFields, WindowLinks } from '@/components/ReadingsWindowBar';
import SectionHeading from '@/components/SectionHeading';
import { useLiveShop, useQueueNews } from '@/hooks/useLiveShop';
import type { ChannelLive } from '@/hooks/useLiveShop';
import { useReadingsView } from '@/hooks/useReadingsView';
import { useShownWindow } from '@/hooks/useShownWindow';
import type { ReadingWindow, Series, Totals } from '@/hooks/useReadingsView';
import { needsLook } from '@/lib/fixes';
import { cycleText, useLabels } from '@/lib/labels';
import { wattsText } from '@/lib/power';
import { machineReadings, shopStatuses } from '@/lib/routes';
import { fmtInZone } from '@/lib/time';
import type { Limits } from '@/lib/chartWindow';
import type {
    Cycle,
    CycleHistory as History,
    MachineStay,
    SharedProps,
} from '@/types';
import type { StatusMachine } from '@/types/status';

/**
 * One machine's readings over a window the owner chooses (008): the chart, cycles, totals and the
 * newest readings in it. A live window follows now and takes in the stream; a past one stays put.
 */
export default function MachineReadings(props: {
    machine: StatusMachine;
    window: ReadingWindow;
    series: Series;
    totals: Totals;
    latest: Row[];
    links: WindowLinks;
    limits: Limits;
    server_now_ms: number;
    threshold_ms: number;
    cycles_in_window: Cycle[];
    history: History;
    /** The orders put in it on the days of `history` (014). */
    orders: MachineStay[];
    fields?: WindowFields & { before?: string };
}) {
    const { machine, server_now_ms, threshold_ms, history } = props;
    const fields = props.fields ?? {};
    const { currentShop } = usePage<SharedProps>().props;
    const labels = useLabels();
    useQueueNews(['machine', 'orders']);
    const shopId = currentShop!.id;
    const tz = currentShop!.time_zone;
    const meter = machine.meter;
    const path = machineReadings.index.url(shopId, machine.id);

    const initial = useMemo(
        (): Record<string, ChannelLive> =>
            meter
                ? {
                      [meter.channel_id]: {
                          state: {
                              state: meter.state,
                              gap_cause: meter.gap_cause,
                              since_ms: meter.since_ms,
                              status: machine.status,
                          },
                      },
                  }
                : {},
        [meter, machine.status],
    );
    const live = useLiveShop(shopId, {
        serverNowMs: server_now_ms,
        thresholdMs: threshold_ms,
        initial,
        initialMachines: {
            [machine.id]: {
                cycle: machine.cycle,
                cycles_today: machine.cycles_today,
            },
        },
    });
    const view = useReadingsView(
        {
            window: props.window,
            links: props.links,
            series: props.series,
            totals: props.totals,
            latest: props.latest,
            cycles: props.cycles_in_window,
        },
        Object.keys(fields).length > 0,
        meter ? live.channel(meter.channel_id).reading : undefined,
        threshold_ms,
    );
    const open = live.machine(machine.id).cycle;
    const bands = useMemo(() => {
        const shown = view.cycles.filter((c) => c.id !== open?.id);
        const running = open && view.window.live ? [open] : [];

        return [...shown, ...running].map((c) => ({
            from_ms: c.started_ms,
            to_ms: c.ended_ms,
            label: `Cycle from ${fmtInZone(c.started_ms, tz)}${c.ended_ms === null ? ', still running' : ` to ${fmtInZone(c.ended_ms, tz)}`}, ${cycleText(labels, c.status).toLowerCase()}`,
        }));
    }, [view.cycles, view.window.live, open, tz, labels]);

    const state = !meter
        ? 'unassigned'
        : meter.enabled
          ? (live.channel(meter.channel_id).state?.state ?? meter.state)
          : 'disabled';
    const status =
        (meter && live.channel(meter.channel_id).state?.status) ||
        machine.status;
    const { fromMs, toMs, onGesture, said } = useShownWindow(
        view.window,
        props.limits,
        live.now,
        path,
        tz,
    );
    const points = useMemo(
        () =>
            view.series.points.map(([ts_ms, power_w]) => ({ ts_ms, power_w })),
        [view.series.points],
    );
    const last = view.latest.at(0) ?? null;
    const fresh =
        last !== null &&
        view.window.live &&
        state === 'recording' &&
        live.now - last.ts_ms <= threshold_ms;
    const { peak_w: peak, count } = view.totals;

    const show = (from: string, to: string) =>
        router.get(
            path,
            { from, to },
            { preserveState: true, preserveScroll: true },
        );

    const kind = machine.kind === 'dryer' ? 'dryer' : 'washer';

    return (
        <>
            <div className="mb-3">
                <Link
                    href={`${shopStatuses.show.url(shopId)}${meter ? `#meter-${meter.id}` : ''}`}
                    className="inline-flex min-h-11 items-center text-sm font-semibold text-[#e2e2e2] underline-offset-4 hover:text-foreground hover:underline"
                >
                    ← All machines
                </Link>
                <PageHeader
                    label={labels.machine_kinds[machine.kind] ?? machine.kind}
                    title={machine.name}
                    picture={<MachinePicture kind={kind} status={status} />}
                >
                    {/* The room of its fullest state, so that nothing moves from one to another. */}
                    <div className="min-h-22 text-sm phone:min-h-0">
                        <div className="flex min-h-6 flex-wrap items-center gap-x-1.5">
                            <MachineStatusBadge
                                status={status}
                                nowMs={live.now}
                                tz={tz}
                            />
                            {meter && (
                                <span className="phone:basis-full">
                                    <span className="phone:hidden">· </span>
                                    Meter {meter.mac}
                                    {meter.channels > 1 &&
                                        ` · Channel ${meter.channel}`}
                                </span>
                            )}
                        </div>
                        {machine.load && <MachineOrders load={machine.load} />}
                        {meter && needsLook(status) && (
                            <OfflineDetail
                                status={status}
                                machine={machine.name}
                                meter={meter}
                            />
                        )}
                    </div>
                </PageHeader>
            </div>

            <ReadingsWindowBar
                fromMs={view.window.from_ms}
                toMs={view.window.to_ms}
                tz={tz}
                fields={fields}
                links={view.links}
                onSubmit={show}
            />

            <ReadingStats
                last={last}
                fresh={fresh}
                totals={view.totals}
                tz={tz}
            />

            <section
                aria-labelledby="chart-heading"
                className="rounded-[10px] bg-[#1a1a1a] p-4"
            >
                <SectionHeading
                    id="chart-heading"
                    note={`${count.toLocaleString('en-US')} readings`}
                >
                    Power
                </SectionHeading>
                <div className="mt-4">
                    <PowerChart
                        colour={machineColour(kind)}
                        points={points}
                        fromMs={fromMs}
                        toMs={toMs}
                        gaps={view.series.gaps}
                        tz={tz}
                        bands={bands}
                        onGesture={onGesture}
                        label={
                            count
                                ? `Power from ${fmtInZone(fromMs, tz)} to ${fmtInZone(toMs, tz)}${peak !== null ? `, peak ${wattsText(peak)}` : ''}`
                                : 'No readings in this window'
                        }
                    />
                    <p aria-live="polite" className="sr-only">
                        {said}
                    </p>
                </div>
            </section>

            <section
                aria-labelledby="cycles-heading"
                className="rounded-[10px] bg-[#1a1a1a] p-4"
            >
                <SectionHeading
                    id="cycles-heading"
                    note={`${live.machine(machine.id).cycles_today} today. Shaded on the chart above.`}
                >
                    Cycles
                </SectionHeading>
                <div className="mt-4">
                    <CycleHistory
                        history={history}
                        tz={tz}
                        refusal={fields.before}
                        olderHref={
                            history.before
                                ? `${path}?before=${history.before}`
                                : null
                        }
                    />
                </div>
            </section>

            <section
                aria-labelledby="orders-heading"
                className="rounded-[10px] bg-[#1a1a1a] p-4"
            >
                <SectionHeading
                    id="orders-heading"
                    note="Those put in on the days above."
                >
                    Orders
                </SectionHeading>
                <div className="mt-4">
                    <MachineStays stays={props.orders} tz={tz} />
                </div>
            </section>

            <ReadingsTable rows={view.latest} tz={tz} />
        </>
    );
}

MachineReadings.layout = ({ machine }: { machine: StatusMachine }) => ({
    title: machine.name,
    section: 'status',
    tint: machine.kind === 'dryer' ? '#7D2013' : '#0B2C70',
});
