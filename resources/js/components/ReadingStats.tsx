import type { ReactNode } from 'react';
import { wattsText } from '@/components/PowerChart';
import type { Row } from '@/components/ReadingsTable';
import { ShopTime } from '@/components/ShopTime';
import type { Totals } from '@/hooks/useReadingsView';

/** Power now (or last), voltage, current, and the window's energy and peak from the server. */
export default function ReadingStats({
    last,
    fresh,
    totals,
    tz,
}: {
    last: Row | null;
    fresh: boolean;
    totals: Totals;
    tz: string;
}) {
    const { energy_wh: energy, peak_w: peak } = totals;

    return (
        <dl className="grid grid-cols-2 gap-4 md:grid-cols-4">
            <Stat
                term={fresh ? 'Power now' : 'Last power'}
                value={last ? wattsText(last.power_w) : '—'}
                note={
                    last && !fresh ? (
                        <ShopTime ms={last.ts_ms} tz={tz} showZone={false} />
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
                term="Energy in this window"
                value={`${energy.toFixed(energy < 10 ? 2 : 0)} Wh`}
                note={peak !== null ? `Peak ${wattsText(peak)}` : undefined}
            />
        </dl>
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
    note?: ReactNode;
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
