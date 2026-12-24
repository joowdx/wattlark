import { Link, usePage } from '@inertiajs/react';
import CloseShift from '@/components/CloseShift';
import Heading from '@/components/Heading';
import { tookText } from '@/components/MethodTotals';
import OfflineNotice from '@/components/OfflineNotice';
import SaleList from '@/components/SaleList';
import SalesNav from '@/components/SalesNav';
import ShiftNotes from '@/components/ShiftNotes';
import ShiftSummary from '@/components/ShiftSummary';
import { VoidNote } from '@/components/SaleVoid';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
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
 * requests still waiting when it closed, and a close form while it is open. Sales made after it
 * closed stand apart (013 AS6-3).
 */
export default function ShiftShow({
    shift,
    sales,
    after_closing,
    pending_at_close,
    can_close,
}: {
    shift: Summary;
    sales: Sale[];
    after_closing: Sale[];
    pending_at_close: VoidInfo[];
    can_close: boolean;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const open = shift.closed_ms === null;

    return (
        <>
            <SalesNav current="shifts" />
            <Heading
                title={`${shift.attendant}'s shift`}
                description={
                    open
                        ? 'Still open. Sales rung up at the counter appear here.'
                        : `Closed by ${withDevice(shift.closed_by ?? '', shift.closed_device)}.`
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
            <div className="grid items-start gap-6 lg:grid-cols-[1fr_22rem]">
                <div className="flex flex-col gap-6">
                    <section
                        aria-labelledby="shift-sales"
                        className="flex flex-col gap-4"
                    >
                        <Heading
                            id="shift-sales"
                            variant="small"
                            title="Sales"
                        />
                        <SaleList sales={sales} tz={tz} allVoids />
                    </section>
                    {after_closing.length > 0 && (
                        <section
                            aria-labelledby="shift-after"
                            className="flex flex-col gap-4"
                        >
                            <Heading
                                id="shift-after"
                                variant="small"
                                title="Made after closing"
                                description={`Not in the expected cash of this shift: ${tookText(shift.after_closing.cash, shift.after_closing.methods)}.`}
                            />
                            <SaleList sales={after_closing} tz={tz} allVoids />
                        </section>
                    )}
                </div>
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
        </>
    );
}

ShiftShow.layout = ({ shift }: { shift: Summary }) => ({
    title: `${shift.attendant}'s shift`,
    section: 'sales',
});
