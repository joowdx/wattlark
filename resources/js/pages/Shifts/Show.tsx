import { Link, usePage } from '@inertiajs/react';
import CloseShift from '@/components/CloseShift';
import Heading from '@/components/Heading';
import SaleList from '@/components/SaleList';
import SalesNav from '@/components/SalesNav';
import ShiftSummary from '@/components/ShiftSummary';
import { VoidNote } from '@/components/SaleVoid';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout';
import { withDevice } from '@/lib/labels';
import { shiftReconciliations } from '@/lib/routes';
import type {
    Sale,
    SharedProps,
    ShiftSummary as Summary,
    VoidInfo,
} from '@/types';

/**
 * One shift (003 AS4-3, AS4-4): what it took, every sale in the order rung up with each void, the
 * requests still waiting when it closed, and a close form while it is open.
 */
export default function ShiftShow({
    shift,
    sales,
    pending_at_close,
    can_close,
}: {
    shift: Summary;
    sales: Sale[];
    pending_at_close: VoidInfo[];
    can_close: boolean;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const open = shift.closed_ms === null;

    return (
        <AppLayout title={`${shift.attendant}'s shift`} section="sales">
            <SalesNav current="shifts" />
            <Heading
                title={`${shift.attendant}'s shift`}
                description={
                    open
                        ? 'Still open. Sales rung up at the counter appear here.'
                        : `Closed by ${withDevice(shift.closed_by ?? '', shift.closed_device)}.`
                }
            />
            {shift.clock_flag && (
                <Alert>
                    <AlertTitle>The clock changed during this shift</AlertTitle>
                    <AlertDescription>
                        The shop computer's clock was adjusted while the shift
                        was open, so sale times may be off by that amount.
                    </AlertDescription>
                </Alert>
            )}
            <div className="grid items-start gap-6 lg:grid-cols-[1fr_22rem]">
                <section
                    aria-labelledby="shift-sales"
                    className="flex flex-col gap-4"
                >
                    <Heading id="shift-sales" variant="small" title="Sales" />
                    <SaleList sales={sales} tz={tz} allVoids />
                </section>
                <div className="flex flex-col gap-6">
                    <Button variant="outline" asChild className="min-h-11">
                        <Link href={shiftReconciliations.show.url(shift.id)}>
                            Check against the machines
                        </Link>
                    </Button>
                    <ShiftSummary
                        shift={shift}
                        tz={tz}
                        title={open ? 'So far' : 'At the close'}
                    />
                    {shift.adjustment && (
                        <Alert>
                            <AlertTitle>
                                Adjustment after close: {shift.adjustment.text}
                            </AlertTitle>
                            <AlertDescription>
                                Cash sales voided after the count. The drawer
                                held this much more than the sales now show.
                            </AlertDescription>
                        </Alert>
                    )}
                    {pending_at_close.length > 0 && (
                        <section
                            aria-labelledby="shift-pending"
                            className="flex flex-col gap-2"
                        >
                            <Heading
                                id="shift-pending"
                                variant="small"
                                title="Waiting when it closed"
                            />
                            <ul className="flex flex-col gap-2 rounded-xl border bg-card p-4 shadow-xs">
                                {pending_at_close.map((v) => (
                                    <li key={v.id}>
                                        <VoidNote info={v} />
                                    </li>
                                ))}
                            </ul>
                        </section>
                    )}
                    {can_close && (
                        <CloseShift
                            shiftId={shift.id}
                            description={`Close ${shift.attendant}'s shift with the cash you count in the drawer.`}
                        />
                    )}
                </div>
            </div>
        </AppLayout>
    );
}
