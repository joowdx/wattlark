import { ChevronRight } from 'lucide-react';
import { useState } from 'react';
import PaymentNote from '@/components/PaymentNote';
import PaymentSheet from '@/components/PaymentSheet';
import ReceiptThumb from '@/components/ReceiptThumb';
import { DayTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import { usePaymentChanges } from '@/hooks/usePaymentChanges';
import { withDevice } from '@/lib/labels';
import type { TakenPayment } from '@/types';

/** The payments of a sale, without cash paid at once: its card says "Cash" already (026 AS7-5). */
export function PaymentLines({
    payments,
    tz,
}: {
    payments: TakenPayment[];
    tz: string;
}) {
    const shown = payments.filter((p) => p.later || p.method);

    return (
        shown.length > 0 && (
            <ul
                aria-label="Payments"
                className="mt-3 flex w-full flex-col gap-2 text-sm text-muted-foreground first:mt-0"
            >
                {shown.map((payment) => (
                    <li key={payment.id}>
                        <PaymentLine payment={payment} tz={tz} />
                    </li>
                ))}
            </ul>
        )
    );
}

/** A payment in one line, which opens it (026 US7). */
export default function PaymentLine({
    payment: loaded,
    tz,
}: {
    payment: TakenPayment;
    tz: string;
}) {
    const [open, setOpen] = useState(false);
    const changes = usePaymentChanges(`payment-${loaded.id}`);
    const payment = changes.now(loaded);
    const { method, reference } = payment;

    return (
        <>
            <Button
                variant="secondary"
                className="h-auto min-h-14 w-full max-w-xl justify-start gap-3 rounded-lg bg-white/10 py-1.5 pr-3 pl-1.5 text-left font-normal whitespace-normal text-foreground hover:bg-white/15"
                onClick={() => setOpen(true)}
            >
                <ReceiptThumb payment={payment} />
                <span className="flex min-w-0 flex-1 flex-col wrap-anywhere">
                    <span>
                        <strong>
                            {method ? `Paid by ${method.name}` : 'Paid in cash'}
                        </strong>
                        , <DayTime ms={payment.ts_ms} tz={tz} />
                        {reference && ` · ${reference}`}
                        {payment.taken_by_other &&
                            ` · taken by ${withDevice(payment.by, payment.device)}`}
                    </span>
                    <PaymentNote payment={payment} tz={tz} />
                </span>
                <ChevronRight className="shrink-0" aria-hidden="true" />
            </Button>
            {open && (
                <PaymentSheet
                    payment={payment}
                    tz={tz}
                    changes={changes}
                    onClose={() => setOpen(false)}
                />
            )}
        </>
    );
}
