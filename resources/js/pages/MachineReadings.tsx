import { Link, router, usePage } from '@inertiajs/react';
import { useMemo } from 'react';
import ConnectionBanner from '@/components/ConnectionBanner';
import CycleHistory from '@/components/CycleHistory';
import Heading from '@/components/Heading';
import MachineStatusBadge, {
    OfflineDetail,
} from '@/components/MachineStatusBadge';
import PowerChart, { wattsText } from '@/components/PowerChart';
import ReadingStats from '@/components/ReadingStats';
import ReadingsTable from '@/components/ReadingsTable';
import type { Row } from '@/components/ReadingsTable';
import ReadingsWindowBar from '@/components/ReadingsWindowBar';
import type { WindowFields, WindowLinks } from '@/components/ReadingsWindowBar';
import { useLiveShop } from '@/hooks/useLiveShop';
import type { DeviceLive } from '@/hooks/useLiveShop';
import { useReadingsView } from '@/hooks/useReadingsView';
import { useShownWindow } from '@/hooks/useShownWindow';
import type { ReadingWindow, Series, Totals } from '@/hooks/useReadingsView';
import AppLayout from '@/layouts/AppLayout';
import { cycleText, useLabels } from '@/lib/labels';
import { machineReadings, shopStatuses } from '@/lib/routes';
import { fmtInZone } from '@/lib/time';
import type { StatusMachine } from '@/pages/Status';
import type { Limits } from '@/lib/chartWindow';
import type { Cycle, CycleHistory as History, SharedProps } from '@/types';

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
    fields?: WindowFields & { before?: string };
}) {
    const { machine, server_now_ms, threshold_ms, history } = props;
    const fields = props.fields ?? {};
    const { currentShop } = usePage<SharedProps>().props;
    const labels = useLabels();
    const shopId = currentShop!.id;
    const tz = currentShop!.time_zone;
    const device = machine.device;
    const path = machineReadings.index.url(shopId, machine.id);

    const initial = useMemo(
        (): Record<string, DeviceLive> =>
            device
                ? {
                      [device.id]: {
                          state: {
                              state: device.state,
                              gap_cause: device.gap_cause,
                              since_ms: device.since_ms,
                              status: machine.status,
                          },
                      },
                  }
                : {},
        [device, machine.status],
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
        device ? live.device(device.id).reading : undefined,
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

    const state = !device
        ? 'unassigned'
        : device.enabled
          ? (live.device(device.id).state?.state ?? device.state)
          : 'disabled';
    const status =
        (device && live.device(device.id).state?.status) || machine.status;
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

    const description = [
        labels.machine_kinds[machine.kind] ?? machine.kind,
        device ? `Plug ${device.mac}` : 'No plug on this machine',
    ].join(' · ');

    return (
        <AppLayout title={machine.name} section="status">
            <div className="space-y-3">
                <Link
                    href={`${shopStatuses.show.url(shopId)}${device ? `#device-${device.id}` : ''}`}
                    className="inline-flex min-h-11 items-center text-sm text-muted-foreground underline-offset-4 hover:text-foreground hover:underline"
                >
                    ← All machines
                </Link>
                <Heading title={machine.name} description={description}>
                    <MachineStatusBadge
                        status={status}
                        nowMs={live.now}
                        tz={tz}
                    />
                </Heading>
                {status.code === 'offline' && (
                    <div className="text-sm text-muted-foreground">
                        <OfflineDetail status={status} />
                    </div>
                )}
                <ConnectionBanner connected={live.connected} />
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
                className="rounded-xl border bg-card p-4 shadow-xs"
            >
                <Heading
                    variant="small"
                    id="chart-heading"
                    title="Power"
                    description={`${count.toLocaleString('en-US')} readings`}
                />
                <div className="mt-4">
                    <PowerChart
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
                className="rounded-xl border bg-card p-4 shadow-xs"
            >
                <Heading
                    variant="small"
                    id="cycles-heading"
                    title="Cycles"
                    description={`${live.machine(machine.id).cycles_today} today. Shaded on the chart above.`}
                />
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

            <ReadingsTable rows={view.latest} tz={tz} />
        </AppLayout>
    );
}
