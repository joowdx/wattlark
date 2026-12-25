import { Link, usePage } from '@inertiajs/react';
import CloseShift from '@/components/CloseShift';
import Initial from '@/components/Initial';
import { tookText } from '@/components/MethodTotals';
import OfflineNotice from '@/components/OfflineNotice';
import SaleList from '@/components/SaleList';
import SalesHeader from '@/components/SalesHeader';
import SectionHeading from '@/components/SectionHeading';
import { EarlierOrders, NotPaidOrders } from '@/components/ShiftOrders';
import ShiftNotes from '@/components/ShiftNotes';
import ShiftSummary from '@/components/ShiftSummary';
import { VoidNote } from '@/components/SaleVoid';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { PANEL } from '@/lib/look';
import { withDevice } from '@/lib/labels';
import { shiftReconciliations } from '@/lib/routes';
import { salesLayout } from '@/lib/sales';
import { cn } from '@/lib/utils';
import type {
    EarlierPayment,
    Sale,
    SharedProps,
    ShiftSummary as Summary,
    VoidInfo,
} from '@/types';

/**
 * One shift (003 AS4-3, AS4-4): what it took, every sale in the order rung up with each void, the
 * requests still waiting when it closed, and a close form while it is open. Sales made after it
 * closed stand apart (013 AS6-3).
 */
export default function ShiftShow({
    shift,
    sales,
    after_closing,
    not_paid,
    earlier,
    pending_at_close,
    can_close,
}: {
    shift: Summary;
    sales: Sale[];
    after_closing: Sale[];
    /** Its orders nobody had paid when it closed, or while it is open, not yet. */
    not_paid: Sale[];
    earlier: EarlierPayment[];
    pending_at_close: VoidInfo[];
    can_close: boolean;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const open = shift.closed_ms === null;

    return (
        <>
            <SalesHeader
                current="shifts"
                title={`${shift.attendant}'s shift`}
                picture={
                    <Initial
                        name={shift.attendant}
                        className="aspect-square size-auto w-full text-7xl"
                    />
                }
                now={
                    open
                        ? 'Still open'
                        : `Closed by ${withDevice(shift.closed_by ?? '', shift.closed_device)}`
                }
                about={
                    open
                        ? 'Sales rung up at the counter appear here.'
                        : 'What sold, and the cash counted.'
                }
            />
            <OfflineNotice endMs={shift.closed_ms} />
            <ShiftNotes shift={shift} tz={tz} />
            {shift.clock_flag && (
                <Alert>
                    <AlertTitle>The clock changed during this shift</AlertTitle>
                    <AlertDescription>
                        The shop computer's clock was adjusted while the shift
                        was open, so sale times may be off by that amount.
                    </AlertDescription>
                </Alert>
            )}
            <ShiftSummary
                shift={shift}
                tz={tz}
                title={open ? 'So far' : 'At the close'}
            />
            <div className="grid items-start gap-x-6 gap-y-8 min-[1181px]:grid-cols-[minmax(0,1fr)_23rem]">
                <div className="flex min-w-0 flex-col gap-8">
                    <section
                        aria-labelledby="shift-sales"
                        className="flex flex-col gap-4"
                    >
                        <SectionHeading id="shift-sales">Sales</SectionHeading>
                        <SaleList sales={sales} tz={tz} allVoids />
                    </section>
                    <NotPaidOrders
                        title={
                            open ? 'Not paid yet' : 'Not paid when it closed'
                        }
                        sales={not_paid}
                        tz={tz}
                    />
                    <EarlierOrders payments={earlier} tz={tz} />
                    {after_closing.length > 0 && (
                        <section
                            aria-labelledby="shift-after"
                            className="flex flex-col gap-4"
                        >
                            <SectionHeading
                                id="shift-after"
                                note={`Not in the expected cash of this shift: ${tookText(shift.after_closing.cash, shift.after_closing.methods)}.`}
                            >
                                Made after closing
                            </SectionHeading>
                            <SaleList sales={after_closing} tz={tz} allVoids />
                        </section>
                    )}
                </div>
                <div className="flex flex-col gap-6">
                    <Button variant="outline" asChild>
                        <Link href={shiftReconciliations.show.url(shift.id)}>
                            Check against the machines
                        </Link>
                    </Button>
                    {pending_at_close.length > 0 && (
                        <section
                            aria-labelledby="shift-pending"
                            className="flex flex-col gap-2"
                        >
                            <SectionHeading id="shift-pending">
                                Waiting when it closed
                            </SectionHeading>
                            <ul className={cn(PANEL, 'flex flex-col gap-3')}>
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
        </>
    );
}

ShiftShow.layout = ({ shift }: { shift: Summary }) =>
    salesLayout('shifts', `${shift.attendant}'s shift`);
