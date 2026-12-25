import DataTable from '@/components/DataTable';
import type { Column } from '@/components/DataTable';
import Empty from '@/components/Empty';
import { DayTime, ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { withDevice } from '@/lib/labels';
import { SAID, stepText, WHY } from '@/lib/queueSteps';
import type { OrderRow, OrderStep } from '@/types';

/** Every step marked on an order, the oldest first, with what became of it (014 AS5-3). */
export default function OrderSteps({
    order,
    steps,
    tz,
}: {
    order: OrderRow;
    steps: OrderStep[];
    tz: string;
}) {
    if (steps.length === 0) {
        return <Empty>No step yet.</Empty>;
    }

    const columns: Column<OrderStep>[] = [
        {
            key: 'step',
            label: 'Step',
            long: true,
            cell: (step) => (
                <span className="font-semibold wrap-anywhere">
                    {stepText(step, steps, order)}
                    {step.running && SAID[step.running]}
                </span>
            ),
        },
        {
            key: 'time',
            label: 'When',
            cell: (step) => <DayTime ms={step.ts_ms} tz={tz} />,
        },
        {
            key: 'by',
            label: 'Who',
            cell: ({ by, device }) => (
                <span className="wrap-anywhere">{withDevice(by, device)}</span>
            ),
        },
        {
            key: 'note',
            label: 'Note',
            long: true,
            cell: (step) => <Notes step={step} tz={tz} />,
        },
    ];

    return (
        <DataTable
            label="Steps"
            rows={steps}
            rowKey={({ id }) => id}
            columns={columns}
        />
    );
}

function Notes({ step, tz }: { step: OrderStep; tz: string }) {
    return (
        <div className="flex flex-col items-start gap-1 whitespace-normal">
            {step.outcome === 'taken_back' && (
                <Badge variant="outline">Taken back</Badge>
            )}
            {step.outcome === 'no_effect' && (
                <span className="text-warning">
                    Had no effect: {WHY[step.why]}
                </span>
            )}
            {step.reason && (
                <span className="wrap-anywhere">Reason: {step.reason}</span>
            )}
            {step.late && (
                <span className="text-muted-foreground">
                    Arrived later, at{' '}
                    <ShopTime
                        ms={step.arrived_ms}
                        tz={tz}
                        seconds={false}
                        showZone={false}
                        nowMs={step.ts_ms}
                    />
                </span>
            )}
            {!step.time_certain && (
                <span className="text-muted-foreground">Time not certain</span>
            )}
        </div>
    );
}
