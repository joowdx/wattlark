import { Link, usePage } from '@inertiajs/react';
import { useEffect, useMemo, useState } from 'react';
import ConnectionBanner from '@/components/ConnectionBanner';
import CycleHistory from '@/components/CycleHistory';
import GapBadge from '@/components/GapBadge';
import Heading from '@/components/Heading';
import PowerChart, { wattsText } from '@/components/PowerChart';
import { ShopTime } from '@/components/ShopTime';
import { useLiveShop } from '@/hooks/useLiveShop';
import type { DeviceLive } from '@/hooks/useLiveShop';
import AppLayout from '@/layouts/AppLayout';
import { cycleText, useLabels } from '@/lib/labels';
import { machineReadings, shopStatuses } from '@/lib/routes';
import { fmtInZone } from '@/lib/time';
import type { StatusMachine } from '@/pages/Status';
import type { Cycle, CycleHistory as History, SharedProps } from '@/types';

export type Row = {
    ts_ms: number;
    power_w: number;
    voltage_v: number | null;
    current_a: number | null;
    relay_on: boolean;
};

type Window = { from_ms: number; to_ms: number; ends_now: boolean };

/** How much the page shows (READINGS_WINDOW_MS on the server). */
const WINDOW_MS = 3_600_000;
/** Rows in the list under the chart. */
const LIST_ROWS = 20;

/** Watt-hours over the rows, counting no energy across a silence longer than `maxGapMs`. */
export function energyWh(rows: readonly Row[], maxGapMs: number): number {
    let wh = 0;

    for (let i = 1; i < rows.length; i++) {
        const dt = rows[i].ts_ms - rows[i - 1].ts_ms;

        if (dt <= maxGapMs) {
            wh +=
                (((rows[i].power_w + rows[i - 1].power_w) / 2) * dt) /
                3_600_000;
        }
    }

    return wh;
}

/**
 * One machine's readings: what it draws now, its last hour as a chart and a list. While it
 * records, the live stream moves everything on each second; when it does not, the page shows
 * the last hour it recorded and says so.
 */
export default function MachineReadings({
    machine,
    readings,
    window,
    server_now_ms,
    threshold_ms,
    cycles_in_window,
    history,
    fields = {},
}: {
    machine: StatusMachine;
    readings: Row[];
    window: Window;
    server_now_ms: number;
    threshold_ms: number;
    cycles_in_window: Cycle[];
    history: History;
    fields?: { before?: string };
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const labels = useLabels();
    const shopId = currentShop!.id;
    const tz = currentShop!.time_zone;
    const device = machine.device;

    const initial = useMemo(
        (): Record<string, DeviceLive> =>
            device
                ? {
                      [device.id]: {
                          state: {
                              state: device.state,
                              gap_cause: device.gap_cause,
                              since_ms: device.since_ms,
                          },
                      },
                  }
                : {},
        [device],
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
    const open = live.machine(machine.id).cycle;
    const bands = useMemo(() => {
        const shown = cycles_in_window.filter((c) => c.id !== open?.id);

        return [...shown, ...(open ? [open] : [])].map((c) => ({
            from_ms: c.started_ms,
            to_ms: c.ended_ms,
            label: `Cycle from ${fmtInZone(c.started_ms, tz)}${c.ended_ms === null ? ', still running' : ` to ${fmtInZone(c.ended_ms, tz)}`}, ${cycleText(labels, c.status).toLowerCase()}`,
        }));
    }, [cycles_in_window, open, tz, labels]);

    const [rows, setRows] = useState(readings);
    const [endsNow, setEndsNow] = useState(window.ends_now);
    const incoming = device ? live.device(device.id).reading : undefined;

    // A reading newer than any shown joins the list; the first one ends an old window.
    useEffect(() => {
        if (!incoming) {
            return;
        }

        const row: Row = {
            ts_ms: incoming.ts_ms,
            power_w: incoming.power_w,
            voltage_v: incoming.voltage_v ?? null,
            current_a: incoming.current_a ?? null,
            relay_on: incoming.relay_on ?? true,
        };
        // eslint-disable-next-line react-hooks/set-state-in-effect
        setRows((prev) => {
            const last = prev.at(-1);

            if (last && last.ts_ms >= row.ts_ms) {
                return prev;
            }

            const from = row.ts_ms - WINDOW_MS;
            const kept = endsNow ? prev.filter((r) => r.ts_ms >= from) : [];

            return [...kept, row];
        });
        setEndsNow(true);
        // Only a new reading matters, not a new object for the same one.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [incoming?.ts_ms]);

    const state = !device
        ? 'unassigned'
        : device.enabled
          ? (live.device(device.id).state?.state ?? device.state)
          : 'disabled';
    const fromMs = endsNow ? live.now - WINDOW_MS : window.from_ms;
    const toMs = endsNow ? live.now : window.to_ms;
    const shown = useMemo(
        () => rows.filter((r) => r.ts_ms >= fromMs && r.ts_ms <= toMs),
        [rows, fromMs, toMs],
    );
    const last = shown.at(-1) ?? null;
    const fresh =
        last !== null &&
        endsNow &&
        state === 'recording' &&
        live.now - last.ts_ms <= threshold_ms;
    const peak = shown.reduce((m, r) => Math.max(m, r.power_w), 0);
    const energy = energyWh(shown, threshold_ms);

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
                    <GapBadge state={state} />
                </Heading>
                <ConnectionBanner connected={live.connected} />
                {!endsNow && (
                    <p
                        role="note"
                        className="rounded-lg border bg-muted px-4 py-3 text-sm"
                    >
                        Not recording now. This is the last hour it recorded, up
                        to {fmtInZone(window.to_ms - 1, tz)}.
                    </p>
                )}
            </div>

            <dl className="grid grid-cols-2 gap-4 md:grid-cols-4">
                <Stat
                    term={fresh ? 'Power now' : 'Last power'}
                    value={last ? wattsText(last.power_w) : '—'}
                    note={
                        last && !fresh ? (
                            <ShopTime
                                ms={last.ts_ms}
                                tz={tz}
                                showZone={false}
                            />
                        ) : undefined
                    }
                    big
                />
                <Stat
                    term="Voltage"
                    value={
                        last?.voltage_v != null
                            ? `${last.voltage_v.toFixed(1)} V`
                            : '—'
                    }
                />
                <Stat
                    term="Current"
                    value={
                        last?.current_a != null
                            ? `${last.current_a.toFixed(2)} A`
                            : '—'
                    }
                />
                <Stat
                    term="Energy in this hour"
                    value={`${energy.toFixed(energy < 10 ? 2 : 0)} Wh`}
                    note={shown.length ? `Peak ${wattsText(peak)}` : undefined}
                />
            </dl>

            <section
                aria-labelledby="chart-heading"
                className="rounded-xl border bg-card p-4 shadow-xs"
            >
                <Heading
                    variant="small"
                    id="chart-heading"
                    title="Power"
                    description={`${shown.length.toLocaleString('en-US')} readings`}
                />
                <div className="mt-4">
                    <PowerChart
                        points={shown}
                        fromMs={fromMs}
                        toMs={toMs}
                        maxGapMs={threshold_ms}
                        tz={tz}
                        bands={bands}
                        label={
                            shown.length
                                ? `Power from ${fmtInZone(fromMs, tz)} to ${fmtInZone(toMs, tz)}, peak ${wattsText(peak)}`
                                : 'No readings in this hour'
                        }
                    />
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
                                ? `${machineReadings.index.url(shopId, machine.id)}?before=${history.before}`
                                : null
                        }
                    />
                </div>
            </section>

            <section
                aria-labelledby="list-heading"
                className="rounded-xl border bg-card shadow-xs"
            >
                <div className="p-4 pb-2">
                    <Heading
                        variant="small"
                        id="list-heading"
                        title="Latest readings"
                        description={`The newest ${LIST_ROWS}, one a second while it records.`}
                    />
                </div>
                {shown.length === 0 ? (
                    <p className="px-4 pb-4 text-sm text-muted-foreground">
                        No readings in this hour.
                    </p>
                ) : (
                    <div
                        className="overflow-x-auto"
                        tabIndex={0}
                        role="region"
                        aria-label="Latest readings"
                    >
                        <table className="w-full text-sm tabular-nums">
                            <thead className="text-left text-muted-foreground">
                                <tr className="border-b">
                                    <th className="px-4 py-2 font-medium">
                                        Time
                                    </th>
                                    <th className="px-4 py-2 text-right font-medium">
                                        Power
                                    </th>
                                    <th className="px-4 py-2 text-right font-medium">
                                        Voltage
                                    </th>
                                    <th className="px-4 py-2 text-right font-medium">
                                        Current
                                    </th>
                                    <th className="px-4 py-2 font-medium">
                                        Relay
                                    </th>
                                </tr>
                            </thead>
                            <tbody>
                                {shown
                                    .slice(-LIST_ROWS)
                                    .reverse()
                                    .map((r) => (
                                        <tr
                                            key={r.ts_ms}
                                            className="border-b last:border-0"
                                        >
                                            <td className="px-4 py-2">
                                                <ShopTime
                                                    ms={r.ts_ms}
                                                    tz={tz}
                                                    showZone={false}
                                                />
                                            </td>
                                            <td className="px-4 py-2 text-right">
                                                {wattsText(r.power_w)}
                                            </td>
                                            <td className="px-4 py-2 text-right">
                                                {r.voltage_v != null
                                                    ? `${r.voltage_v.toFixed(1)} V`
                                                    : '—'}
                                            </td>
                                            <td className="px-4 py-2 text-right">
                                                {r.current_a != null
                                                    ? `${r.current_a.toFixed(2)} A`
                                                    : '—'}
                                            </td>
                                            <td className="px-4 py-2">
                                                {r.relay_on ? 'On' : 'Off'}
                                            </td>
                                        </tr>
                                    ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </section>
        </AppLayout>
    );
}

function Stat({
    term,
    value,
    note,
    big = false,
}: {
    term: string;
    value: string;
    note?: React.ReactNode;
    big?: boolean;
}) {
    return (
        <div className="rounded-xl border bg-card p-4 shadow-xs">
            <dt className="text-sm text-muted-foreground">{term}</dt>
            <dd
                className={
                    big
                        ? 'mt-1 text-2xl font-semibold tracking-tight tabular-nums md:text-3xl'
                        : 'mt-1 text-xl font-semibold tabular-nums'
                }
            >
                {value}
            </dd>
            {note && (
                <dd className="mt-0.5 text-xs text-muted-foreground">{note}</dd>
            )}
        </div>
    );
}
