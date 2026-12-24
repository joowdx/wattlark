import { usePage } from '@inertiajs/react';
import LateTimes from '@/components/LateTimes';
import OwnerMark from '@/components/OwnerMark';
import SaleMarks from '@/components/SaleMarks';
import { RequestVoid, VoidNote } from '@/components/SaleVoid';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { SALE_STATES, paidBy, withDevice } from '@/lib/labels';
import type { Sale, SharedProps } from '@/types';

/**
 * Sales in the order given (003 AS1-2): what was sold, on which machine, and how paid, with the
 * latest void, or every void with `allVoids` (003 AS4-3), and a way to ask for one (003 AS3-1). An
 * owner's sale is marked (011 AS1-6), or with `showPlace` says which shift it is in.
 */
export default function SaleList({
    sales,
    tz,
    allVoids = false,
    showPlace = false,
    empty = 'No sales in this shift yet.',
}: {
    sales: Sale[];
    tz: string;
    allVoids?: boolean;
    showPlace?: boolean;
    empty?: string;
}) {
    const owner = usePage<SharedProps>().props.role === 'owner';

    if (sales.length === 0) {
        return <p className="text-sm text-muted-foreground">{empty}</p>;
    }

    return (
        <ul className="divide-y overflow-hidden rounded-xl border bg-card shadow-xs">
            {sales.map((sale) => (
                <li key={sale.id} className="flex flex-col gap-1 px-4 py-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="flex items-center gap-2">
                            <span className="font-medium tabular-nums">
                                {sale.total.text}
                            </span>
                            <Badge variant="outline">
                                {paidBy(sale.method?.name)}
                            </Badge>
                            {sale.state !== 'recorded' && (
                                <Badge
                                    variant={
                                        sale.state === 'voided'
                                            ? 'destructive'
                                            : 'secondary'
                                    }
                                >
                                    {SALE_STATES[sale.state]}
                                </Badge>
                            )}
                        </div>
                        <ShopTime
                            ms={sale.ts_ms}
                            tz={tz}
                            seconds={false}
                            showZone={false}
                            className="text-sm text-muted-foreground"
                        />
                    </div>
                    <LateTimes
                        ms={sale.ts_ms}
                        arrivedMs={sale.arrived_ms}
                        certain={sale.time_certain}
                    />
                    <ul className="text-sm text-muted-foreground">
                        {sale.lines.map((line, i) => (
                            <li key={i}>
                                {line.quantity} × {line.item_name}
                                {line.machine &&
                                    ` on ${line.machine.name}`},{' '}
                                {line.line_total.text}
                            </li>
                        ))}
                    </ul>
                    {showPlace ? (
                        <p className="text-xs text-muted-foreground">
                            {sale.place
                                ? `In ${sale.place.attendant}'s shift`
                                : 'No shift'}
                        </p>
                    ) : (
                        (sale.device || sale.by_owner) && (
                            <p className="flex items-center gap-2 text-xs text-muted-foreground">
                                {withDevice(sale.recorded_by, sale.device)}
                                {sale.by_owner && <OwnerMark />}
                            </p>
                        )
                    )}
                    {sale.reference && (
                        <p className="text-xs text-muted-foreground">
                            Reference {sale.reference}
                        </p>
                    )}
                    <SaleMarks sale={sale} id={sale.id} />
                    {(allVoids ? sale.voids : sale.voids.slice(0, 1)).map(
                        (v) => (
                            <VoidNote key={v.id} info={v} />
                        ),
                    )}
                    {sale.can_request_void && (
                        <RequestVoid sale={sale} owner={owner} />
                    )}
                </li>
            ))}
        </ul>
    );
}
