import DataTable from '@/components/DataTable';
import Empty from '@/components/Empty';
import { wattsText } from '@/components/PowerChart';
import SectionHeading from '@/components/SectionHeading';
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
    rows: Row[];
    tz: string;
}) {
    return (
        <section
            aria-labelledby="list-heading"
            className="mt-2 flex flex-col gap-4 tabular-nums"
        >
            <SectionHeading
                id="list-heading"
                note="The newest in this window, one a second while it records."
            >
                Latest readings
            </SectionHeading>
            {rows.length === 0 ? (
                <Empty>No readings in this window.</Empty>
            ) : (
                <DataTable
                    label="Latest readings"
                    rows={rows}
                    rowKey={(r) => String(r.ts_ms)}
                    columns={[
                        {
                            key: 'time',
                            label: 'Time',
                            cell: (r) => (
                                <ShopTime
                                    ms={r.ts_ms}
                                    tz={tz}
                                    showZone={false}
                                />
                            ),
                        },
                        {
                            key: 'power',
                            label: 'Power',
                            align: 'end',
                            cell: (r) => wattsText(r.power_w),
                        },
                        {
                            key: 'voltage',
                            label: 'Voltage',
                            align: 'end',
                            cell: (r) =>
                                r.voltage_v != null
                                    ? `${r.voltage_v.toFixed(1)} V`
                                    : '—',
                        },
                        {
                            key: 'current',
                            label: 'Current',
                            align: 'end',
                            cell: (r) =>
                                r.current_a != null
                                    ? `${r.current_a.toFixed(2)} A`
                                    : '—',
                        },
                        {
                            key: 'relay',
                            label: 'Relay',
                            cell: (r) => (r.relay_on ? 'On' : 'Off'),
                        },
                    ]}
                />
            )}
        </section>
    );
}
