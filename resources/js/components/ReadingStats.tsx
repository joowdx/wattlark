import type { ReactNode } from 'react';
import { wattsText } from '@/lib/power';
import type { Row } from '@/components/ReadingsTable';
import { ShopTime } from '@/components/ShopTime';
import StatTile from '@/components/StatTile';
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
        <dl className="grid grid-cols-2 gap-3 md:grid-cols-4">
            <StatTile
                label={fresh ? 'Power now' : 'Last power'}
                value={last ? wattsText(last.power_w) : '—'}
            >
                <Note>
                    {last && !fresh && (
                        <ShopTime ms={last.ts_ms} tz={tz} showZone={false} />
                    )}
                </Note>
            </StatTile>
            <StatTile
                label="Voltage"
                value={
                    last?.voltage_v != null
                        ? `${last.voltage_v.toFixed(1)} V`
                        : '—'
                }
            />
            <StatTile
                label="Current"
                value={
                    last?.current_a != null
                        ? `${last.current_a.toFixed(2)} A`
                        : '—'
                }
            />
            <StatTile
                label="Energy in this window"
                value={`${energy.toFixed(energy < 10 ? 2 : 0)} Wh`}
            >
                <Note>{peak !== null && `Peak ${wattsText(peak)}`}</Note>
            </StatTile>
        </dl>
    );
}

/** The small line under a number, which keeps its room while it has nothing to say. */
function Note({ children }: { children: ReactNode }) {
    return (
        <dd className="min-h-5 text-sm text-muted-foreground">{children}</dd>
    );
}
