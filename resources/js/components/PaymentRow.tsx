import PaymentNote, { hasNote } from '@/components/PaymentNote';
import ReceiptThumb from '@/components/ReceiptThumb';
import ReceivedTick, { TickFailed } from '@/components/ReceivedTick';
import { Button } from '@/components/ui/button';
import { TableCell, TableRow } from '@/components/ui/table';
import type { PaymentChanges } from '@/hooks/usePaymentChanges';
import { paidBy } from '@/lib/labels';
import { timeOfDay } from '@/lib/time';
import { cn } from '@/lib/utils';
import type { TakenPayment } from '@/types';

/** What opens a payment, and has the focus again when it is closed. */
export const openerId = (id: string) => `payment-${id}`;

/** A payment in the list. A tap anywhere but on the tick opens it (026 AS1-1). */
export default function PaymentRow({
    payment,
    tz,
    changes,
    onOpen,
}: {
    payment: TakenPayment;
    tz: string;
    changes: PaymentChanges;
    onOpen: () => void;
}) {
    const { id, name, sold, method, reference, amount } = payment;
    const time = timeOfDay(payment.ts_ms, tz, false);
    const noted = hasNote(payment, tz);
    const alsoSold = sold !== name && sold;

    return (
        <TableRow
            role="row"
            className="relative phone:grid phone:grid-cols-[minmax(0,1fr)_auto_2.75rem] phone:items-center phone:gap-x-2 phone:py-2.5"
        >
            <TableCell
                role="cell"
                className="rounded-l-md text-muted-foreground tabular-nums phone:hidden"
            >
                {time}
            </TableCell>
            <TableCell role="cell" className="phone:p-0">
                <span className="flex min-h-12 items-center gap-3">
                    <ReceiptThumb payment={payment} />
                    <span className="flex min-w-0 flex-1 flex-col">
                        <Button
                            id={openerId(id)}
                            variant="link"
                            className="h-auto min-h-0! justify-start p-0 text-base leading-6 font-semibold text-foreground after:absolute after:inset-0 after:rounded-md focus-visible:ring-0 focus-visible:after:ring-2 focus-visible:after:ring-ring focus-visible:after:ring-inset"
                            onClick={onOpen}
                        >
                            <span className="truncate">{name}</span>
                        </Button>
                        {(noted || alsoSold) && (
                            <span className="flex min-w-0 items-center gap-3 text-sm text-muted-foreground">
                                <PaymentNote payment={payment} tz={tz} />
                                {alsoSold && (
                                    <span
                                        className={cn(
                                            'truncate',
                                            noted && 'phone:hidden',
                                        )}
                                    >
                                        {sold}
                                    </span>
                                )}
                            </span>
                        )}
                        <span className="hidden truncate text-sm text-muted-foreground tabular-nums phone:block">
                            {[time, paidBy(method?.name), reference]
                                .filter(Boolean)
                                .join(', ')}
                        </span>
                        <TickFailed payment={payment} changes={changes} />
                    </span>
                </span>
            </TableCell>
            <TableCell role="cell" className="phone:hidden">
                {paidBy(method?.name)}
                {reference && (
                    <span className="block truncate text-sm text-muted-foreground tabular-nums">
                        {reference}
                    </span>
                )}
            </TableCell>
            <TableCell
                role="cell"
                className={cn(
                    'text-right font-semibold tabular-nums phone:p-0',
                    payment.state !== 'counted' &&
                        'text-muted-foreground line-through',
                )}
            >
                {amount.text}
            </TableCell>
            <TableCell
                role="cell"
                className="rounded-r-md py-0 text-center phone:p-0"
            >
                {method && (
                    <span className="relative z-10 inline-grid size-11 place-items-center align-middle">
                        <ReceivedTick
                            payment={payment}
                            changes={changes}
                            aria-label={`Received, ${name}`}
                            className="after:absolute after:inset-0"
                        />
                    </span>
                )}
            </TableCell>
        </TableRow>
    );
}
