import { usePage } from '@inertiajs/react';
import { RequestVoid, VoidNote } from '@/components/SaleVoid';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { PAYMENTS, SALE_STATES, withDevice } from '@/lib/labels';
import type { Sale, SharedProps } from '@/types';

/**
 * A shift's sales in the order given (003 AS1-2): what was sold, on which machine, and how paid,
 * with the latest void, or every void with `allVoids` (003 AS4-3), and a way to ask for one
 * (003 AS3-1).
 */
export default function SaleList({
    sales,
    tz,
    allVoids = false,
}: {
    sales: Sale[];
    tz: string;
    allVoids?: boolean;
}) {
    const owner = usePage<SharedProps>().props.role === 'owner';

    if (sales.length === 0) {
        return (
            <p className="text-sm text-muted-foreground">
                No sales in this shift yet.
            </p>
        );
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
                                {PAYMENTS[sale.payment]}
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
                    {sale.device && (
                        <p className="text-xs text-muted-foreground">
                            {withDevice(sale.recorded_by, sale.device)}
                        </p>
                    )}
                    {sale.gcash_ref && (
                        <p className="text-xs text-muted-foreground">
                            GCash ref {sale.gcash_ref}
                        </p>
                    )}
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
