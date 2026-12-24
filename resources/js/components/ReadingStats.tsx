import { wattsText } from '@/components/PowerChart';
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
                {last && !fresh && (
                    <dd className="text-sm text-muted-foreground">
                        <ShopTime ms={last.ts_ms} tz={tz} showZone={false} />
                    </dd>
                )}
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
                {peak !== null && (
                    <dd className="text-sm text-muted-foreground">
                        Peak {wattsText(peak)}
                    </dd>
                )}
            </StatTile>
        </dl>
    );
}
