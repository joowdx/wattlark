import PaymentRow from '@/components/PaymentRow';
import {
    Table,
    TableBody,
    TableHead,
    TableHeader,
    TableRow,
} from '@/components/ui/table';
import type { PaymentChanges } from '@/hooks/usePaymentChanges';
import { dayHeading, localDate } from '@/lib/time';
import type { TakenPayment } from '@/types';

/** Payments under the day they were made, in one table. The roles stay when a phone draws no table. */
export default function PaymentTable({
    id,
    rows,
    tz,
    nowMs,
    changes,
    onOpen,
}: {
    id: string;
    rows: TakenPayment[];
    tz: string;
    nowMs: number;
    changes: PaymentChanges;
    onOpen: (payment: TakenPayment) => void;
}) {
    return (
        <Table
            id={id}
            role="table"
            aria-label="Payments"
            className="min-[821px]:table-fixed phone:block"
        >
            <TableHeader role="rowgroup" className="phone:sr-only">
                <TableRow role="row" className="hover:bg-transparent">
                    <TableHead role="columnheader" className="w-26">
                        Time
                    </TableHead>
                    <TableHead role="columnheader">Payment</TableHead>
                    <TableHead role="columnheader" className="w-56 tablet:w-48">
                        Paid by
                    </TableHead>
                    <TableHead role="columnheader" className="w-30 text-right">
                        Amount
                    </TableHead>
                    <TableHead role="columnheader" className="w-28 text-center">
                        Received
                    </TableHead>
                </TableRow>
            </TableHeader>
            {byDay(rows, tz).map(([day, ofDay]) => (
                <TableBody key={day} role="rowgroup" className="phone:block">
                    <TableRow
                        role="row"
                        className="hover:bg-transparent phone:block"
                    >
                        <TableHead
                            role="rowheader"
                            scope="rowgroup"
                            colSpan={5}
                            className="h-auto px-3 pt-7 pb-2 text-lg font-bold whitespace-normal text-foreground phone:block phone:px-0"
                        >
                            <span className="flex items-baseline justify-between gap-3">
                                {dayHeading(ofDay[0].ts_ms, tz, nowMs)}
                                <span
                                    aria-hidden="true"
                                    className="hidden shrink-0 text-sm font-normal text-muted-foreground phone:inline"
                                >
                                    Received
                                </span>
                            </span>
                        </TableHead>
                    </TableRow>
                    {ofDay.map((payment) => (
                        <PaymentRow
                            key={payment.id}
                            payment={payment}
                            tz={tz}
                            changes={changes}
                            onOpen={() => onOpen(payment)}
                        />
                    ))}
                </TableBody>
            ))}
        </Table>
    );
}

/** A day that goes over two loaded pages is still one day. */
function byDay(rows: TakenPayment[], tz: string) {
    const days = new Map<string, TakenPayment[]>();

    for (const row of rows) {
        const day = localDate(row.ts_ms, tz) ?? '';
        days.set(day, [...(days.get(day) ?? []), row]);
    }

    return [...days];
}
