import DataTable from '@/components/DataTable';
import type { Column } from '@/components/DataTable';
import Empty from '@/components/Empty';
import OrderLink from '@/components/OrderLink';
import { DayTime } from '@/components/ShopTime';
import type { MachineStay } from '@/types';

/** The orders that were in a machine, the last one first (014 AS5-5). */
export default function MachineStays({
    stays,
    tz,
}: {
    stays: MachineStay[];
    tz: string;
}) {
    if (stays.length === 0) {
        return <Empty>No order was put in.</Empty>;
    }

    const columns: Column<MachineStay>[] = [
        {
            key: 'order',
            label: 'Order',
            cell: (stay) => <OrderLink order={stay} />,
        },
        {
            key: 'from',
            label: 'Put in',
            cell: (stay) => <DayTime ms={stay.from_ms} tz={tz} />,
        },
        {
            key: 'to',
            label: 'Taken out',
            cell: ({ to_ms }) =>
                to_ms === null ? 'Not yet' : <DayTime ms={to_ms} tz={tz} />,
        },
    ];

    return (
        <DataTable
            label="Orders"
            rows={stays}
            rowKey={({ id, from_ms }) => `${id} ${from_ms}`}
            columns={columns}
        />
    );
}
