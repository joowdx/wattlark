import { useForm, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import LateTimes from '@/components/LateTimes';
import OwnerMark from '@/components/OwnerMark';
import Row from '@/components/Row';
import { PaymentLine } from '@/components/LaterPayments';
import { payText, SalePicture } from '@/components/SaleList';
import SalesHeader from '@/components/SalesHeader';
import SalesPicture from '@/components/SalesPicture';
import { VoidNote } from '@/components/SaleVoid';
import SaleMarks from '@/components/SaleMarks';
import SectionHeading from '@/components/SectionHeading';
import { DayTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { withDevice } from '@/lib/labels';
import { soldContents } from '@/lib/packages';
import { paymentUndoDecisions, voidDecisions } from '@/lib/routes';
import { salesLayout } from '@/lib/sales';
import type { SharedProps, VoidRequestRow } from '@/types';

/** What a request asks for, in its own words: a sale voided, or a payment undone (014 AS8-11). */
const words = ({ payment }: VoidRequestRow) =>
    payment
        ? {
              asked: 'asked to undo the payment',
              approve: 'Undo payment',
              approved: 'Payment undone',
              decision: paymentUndoDecisions,
          }
        : {
              asked: 'asked to void it',
              approve: 'Approve void',
              approved: 'Voided',
              decision: voidDecisions,
          };

/**
 * The owner's void requests (003 AS3-2, AS3-3, AS3-8): the waiting ones to answer, then the answered
 * ones. Payments to undo are among them.
 */
export default function VoidRequests({
    requests,
}: {
    requests: VoidRequestRow[];
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const pending = requests.filter((r) => !r.decision);
    const decided = requests.filter((r) => r.decision);

    return (
        <>
            <SalesHeader
                current="voids"
                title="Voids"
                picture={<SalesPicture page="voids" />}
                now={`${pending.length || 'None'} waiting for your answer`}
                about="Sales to cancel and payments to undo."
            />
            <section
                aria-labelledby="voids-pending"
                className="flex flex-col gap-4"
            >
                <SectionHeading
                    id="voids-pending"
                    note="An approved void takes the sale out of its shift's totals, and an undone payment leaves its order not paid. A rejected one changes nothing."
                >
                    Waiting for you
                </SectionHeading>
                {pending.length === 0 ? (
                    <Empty>No void requests are waiting.</Empty>
                ) : (
                    <ul className="flex flex-col gap-3">
                        {pending.map((r) => (
                            <PendingRequest key={r.id} request={r} tz={tz} />
                        ))}
                    </ul>
                )}
            </section>
            {decided.length > 0 && (
                <section
                    aria-labelledby="voids-decided"
                    className="flex flex-col gap-4"
                >
                    <SectionHeading id="voids-decided">Answered</SectionHeading>
                    <ul className="flex flex-col gap-3">
                        {decided.map((r) => (
                            <SaleRow
                                key={r.id}
                                request={r}
                                tz={tz}
                                actions={<Outcome request={r} />}
                            >
                                <VoidNote info={r} asked={words(r).asked} />
                            </SaleRow>
                        ))}
                    </ul>
                </section>
            )}
        </>
    );
}

VoidRequests.layout = salesLayout('voids');

/** The sale a request is about: what was sold and for how much, when, how paid and by whom; then the payment. */
function SaleRow({
    request: { sale, payment },
    tz,
    actions,
    below,
    children,
}: {
    request: VoidRequestRow;
    tz: string;
    actions?: ReactNode;
    below?: ReactNode;
    children: ReactNode;
}) {
    const sold = sale.lines
        .map((l) =>
            l.quantity === 1 ? l.item_name : `${l.quantity} × ${l.item_name}`,
        )
        .join(', ');
    const packages = sale.lines.filter((l) => l.parts.length > 0);

    return (
        <Row
            picture={<SalePicture lines={sale.lines} />}
            title={[
                sale.order && `Order ${sale.order.number}`,
                sold,
                sale.total.text,
            ]
                .filter(Boolean)
                .join(' · ')}
            actions={actions}
            below={below}
        >
            {packages.map((l, i) => (
                <p key={i} className="wrap-anywhere">
                    {l.item_name}: {soldContents(l.parts)}
                </p>
            ))}
            <p>
                Sold <DayTime ms={sale.ts_ms} tz={tz} /> · {payText(sale)} · by{' '}
                {withDevice(sale.recorded_by, sale.device)}
                {sale.by_owner && (
                    <>
                        {' '}
                        <OwnerMark />
                    </>
                )}
            </p>
            <LateTimes
                ms={sale.ts_ms}
                arrivedMs={sale.arrived_ms}
                certain={sale.time_certain}
            />
            <SaleMarks brief sale={sale} id={sale.id} />
            {payment && <PaymentLine payment={payment} tz={tz} />}
            {children}
        </Row>
    );
}

function Outcome({ request }: { request: VoidRequestRow }) {
    const approved = request.decision?.outcome === 'approve';

    return (
        <>
            <Badge variant={approved ? 'destructive' : 'secondary'}>
                {approved ? words(request).approved : 'Rejected'}
            </Badge>
            {approved && request.after_close && (
                <Badge variant="outline">Adjustment after close</Badge>
            )}
        </>
    );
}

function PendingRequest({
    request,
    tz,
}: {
    request: VoidRequestRow;
    tz: string;
}) {
    const form = useForm<{ outcome: 'approve' | 'reject'; note: string }>({
        outcome: 'approve',
        note: '',
    });
    const { asked, approve, decision } = words(request);
    const answer = (outcome: 'approve' | 'reject') => {
        form.transform((data) => ({ ...data, outcome }));
        form.post(decision.store.url(request.id), {
            preserveScroll: true,
        });
    };

    return (
        <SaleRow
            request={request}
            tz={tz}
            below={
                <>
                    <FormError errors={form.errors} />
                    <div className="flex flex-wrap items-center gap-x-4 gap-y-3">
                        <Field
                            id={`void-note-${request.id}`}
                            label="Note (optional)"
                            hint="The attendant sees it with your answer."
                            autoComplete="off"
                            className="min-w-60 flex-1"
                            value={form.data.note}
                            onChange={(e) =>
                                form.setData('note', e.target.value)
                            }
                            error={form.errors.note}
                        />
                        <div className="flex flex-wrap gap-2">
                            <Button
                                type="button"
                                disabled={form.processing}
                                onClick={() => answer('approve')}
                            >
                                {approve}
                            </Button>
                            <Button
                                type="button"
                                variant="outline"
                                disabled={form.processing}
                                onClick={() => answer('reject')}
                            >
                                Reject
                            </Button>
                        </div>
                    </div>
                </>
            }
        >
            <p className="mt-1 text-base text-foreground">“{request.reason}”</p>
            <p>
                {withDevice(request.requested_by, request.device)} {asked}
            </p>
            <LateTimes
                verb="Asked"
                ms={request.requested_ms}
                arrivedMs={request.arrived_ms}
                certain={request.time_certain}
            />
        </SaleRow>
    );
}
