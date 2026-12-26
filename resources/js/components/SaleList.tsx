import { Link, usePage } from '@inertiajs/react';
import Empty from '@/components/Empty';
import LaterPayments from '@/components/LaterPayments';
import LateTimes from '@/components/LateTimes';
import Mosaic from '@/components/Mosaic';
import OwnerMark from '@/components/OwnerMark';
import Picture from '@/components/Picture';
import Row from '@/components/Row';
import PhotoChanges from '@/components/PhotoChanges';
import SaleMarks, { LineMarks } from '@/components/SaleMarks';
import { RequestVoid, VoidNote } from '@/components/SaleVoid';
import SoldParts from '@/components/SoldParts';
import SoldRows from '@/components/SoldRows';
import SaleUsed from '@/components/uses/SaleUsed';
import { DayTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { SALE_STATES, paidBy, withDevice } from '@/lib/labels';
import { orderTitle, soldSingles } from '@/lib/queue';
import { orders } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { Sale, SalePart, SharedProps, SaleLine } from '@/types';

/**
 * Sales in the order given (003 AS1-2): what was sold and how it was paid, with the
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
        return <Empty>{empty}</Empty>;
    }

    return (
        <ul className="flex flex-col gap-3">
            {sales.map((sale) => (
                <Row
                    key={sale.id}
                    className="[&>div]:items-start"
                    picture={<SalePicture lines={sale.lines} />}
                    title={
                        <span className="flex flex-wrap items-center gap-2">
                            {sale.total.text}
                            {sale.order && (
                                <Link
                                    href={orders.show.url(sale.order.id)}
                                    className="-my-2.5 inline-flex min-h-11 items-center py-2.5"
                                >
                                    <Badge
                                        variant="outline"
                                        className="shrink wrap-anywhere whitespace-normal"
                                    >
                                        {orderTitle(sale.order)}
                                    </Badge>
                                </Link>
                            )}
                            {sale.name && (
                                <Badge
                                    variant="outline"
                                    className="shrink wrap-anywhere whitespace-normal"
                                >
                                    Name on the bag: {sale.name}
                                </Badge>
                            )}
                            <Badge
                                variant="outline"
                                className={cn(sale.owed && 'text-warning')}
                            >
                                {payText(sale)}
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
                        </span>
                    }
                    actions={
                        <DayTime
                            ms={sale.ts_ms}
                            tz={tz}
                            className="text-sm text-muted-foreground"
                        />
                    }
                    below={
                        sale.can_request_void && (
                            <RequestVoid sale={sale} owner={owner} />
                        )
                    }
                >
                    <ul className="text-foreground">
                        {sale.lines.map((line, i) => (
                            <li key={i}>
                                {line.quantity} × {line.item_name},{' '}
                                {line.line_total.text}
                                <LineMarks line={withoutPhotos(line)} />
                                <SoldParts line={line} />
                                {soldSingles(line).map((thing, j) => (
                                    <SoldRows key={j} thing={thing} tz={tz} />
                                ))}
                            </li>
                        ))}
                    </ul>
                    <PhotoChanges sale={sale} tz={tz} />
                    <LateTimes
                        ms={sale.ts_ms}
                        arrivedMs={sale.arrived_ms}
                        certain={sale.time_certain}
                    />
                    {showPlace ? (
                        <p>
                            {sale.place
                                ? `In ${sale.place.attendant}'s shift`
                                : 'No shift'}
                        </p>
                    ) : (
                        (sale.device || sale.by_owner) && (
                            <p className="flex items-center gap-2">
                                {withDevice(sale.recorded_by, sale.device)}
                                {sale.by_owner && <OwnerMark />}
                            </p>
                        )
                    )}
                    {sale.reference && <p>Reference {sale.reference}</p>}
                    <SaleMarks sale={sale} id={sale.id} />
                    <LaterPayments payments={sale.payments} tz={tz} />
                    {(allVoids ? sale.voids : sale.voids.slice(0, 1)).map(
                        (v) => (
                            <VoidNote key={v.id} info={v} />
                        ),
                    )}
                    {sale.used && sale.used.length > 0 && (
                        <SaleUsed
                            used={sale.used}
                            voided={sale.state === 'voided'}
                        />
                    )}
                </Row>
            ))}
        </ul>
    );
}

/** How it was paid; the payments of a sale paid later have their own lines. */
export function payText({ payment, owed, method, state }: Sale): string {
    if (payment !== 'later') {
        return paidBy(method?.name);
    }

    if (owed) {
        return 'Not paid';
    }

    return state === 'voided' ? 'Pay later' : 'Paid later';
}

/** Why photos are missing, without what the rows of the single items say themselves. */
const withoutPhotos = (line: SaleLine) => {
    const why = ({ photos, no_photo }: SaleLine | SalePart) => ({
        no_photo: photos.length > 0 ? null : no_photo,
    });

    return { ...why(line), parts: line.parts.map(why) };
};

/** What was sold: one item's picture, or several as one. */
export function SalePicture({ lines }: { lines: SaleLine[] }) {
    const items = lines.map((l) => ({
        kind: l.item_kind,
        icon: l.icon,
        colour: l.colour,
    }));

    return items.length === 1 ? (
        <Picture {...items[0]} size={64} />
    ) : (
        <Mosaic of={items} size={64} />
    );
}
