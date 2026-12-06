import Heading from '@/components/Heading';
import { wattsText } from '@/components/PowerChart';
import { ShopTime } from '@/components/ShopTime';

export type Row = {
    ts_ms: number;
    power_w: number;
    voltage_v: number | null;
    current_a: number | null;
    relay_on: boolean;
};

/** The newest readings in the shown window, newest first. */
export default function ReadingsTable({
    rows,
    tz,
}: {
    rows: readonly Row[];
    tz: string;
}) {
    return (
        <section
            aria-labelledby="list-heading"
            className="rounded-xl border bg-card shadow-xs"
        >
            <div className="p-4 pb-2">
                <Heading
                    variant="small"
                    id="list-heading"
                    title="Latest readings"
                    description="The newest in this window, one a second while it records."
                />
            </div>
            {rows.length === 0 ? (
                <p className="px-4 pb-4 text-sm text-muted-foreground">
                    No readings in this window.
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
                                <th className="px-4 py-2 font-medium">Time</th>
                                <th className="px-4 py-2 text-right font-medium">
                                    Power
                                </th>
                                <th className="px-4 py-2 text-right font-medium">
                                    Voltage
                                </th>
                                <th className="px-4 py-2 text-right font-medium">
                                    Current
                                </th>
                                <th className="px-4 py-2 font-medium">Relay</th>
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map((r) => (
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
    );
}
