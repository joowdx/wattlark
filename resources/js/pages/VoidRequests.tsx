import { useForm, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import LateTimes from '@/components/LateTimes';
import OwnerMark from '@/components/OwnerMark';
import PageHeader from '@/components/PageHeader';
import Row from '@/components/Row';
import { SalePicture } from '@/components/SaleList';
import SalesTabs from '@/components/SalesTabs';
import { VoidNote } from '@/components/SaleVoid';
import SaleMarks from '@/components/SaleMarks';
import SectionHeading from '@/components/SectionHeading';
import { DayTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { paidBy, withDevice } from '@/lib/labels';
import { voidDecisions } from '@/lib/routes';
import type { Sale, SharedProps, VoidRequestRow } from '@/types';

/** The owner's void requests (003 AS3-2, AS3-3, AS3-8): the waiting ones to answer, then the answered ones. */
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
            <PageHeader label="Sales" title="Voids">
                {pending.length || 'None'} waiting for your answer
            </PageHeader>
            <SalesTabs current="voids" />
            <section
                aria-labelledby="voids-pending"
                className="flex flex-col gap-4"
            >
                <SectionHeading
                    id="voids-pending"
                    note="An approved void takes the sale out of its shift's totals. A rejected one keeps it."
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
                                sale={r.sale}
                                tz={tz}
                                actions={<Outcome request={r} />}
                            >
                                <VoidNote info={r} />
                            </SaleRow>
                        ))}
                    </ul>
                </section>
            )}
        </>
    );
}

VoidRequests.layout = { title: 'Voids', section: 'sales', tint: '#6B4A08' };

/** The sale a request is about: what was sold and for how much, when, how paid and by whom. */
function SaleRow({
    sale,
    tz,
    actions,
    below,
    children,
}: {
    sale: Sale;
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

    return (
        <Row
            picture={<SalePicture lines={sale.lines} />}
            title={`${sold} · ${sale.total.text}`}
            actions={actions}
            below={below}
        >
            <p>
                Sold <DayTime ms={sale.ts_ms} tz={tz} /> ·{' '}
                {paidBy(sale.method?.name)} · by{' '}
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
            {children}
        </Row>
    );
}

function Outcome({ request }: { request: VoidRequestRow }) {
    const voided = request.decision?.outcome === 'approve';

    return (
        <>
            <Badge variant={voided ? 'destructive' : 'secondary'}>
                {voided ? 'Voided' : 'Rejected'}
            </Badge>
            {voided && request.after_close && (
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
    const answer = (outcome: 'approve' | 'reject') => {
        form.transform((data) => ({ ...data, outcome }));
        form.post(voidDecisions.store.url(request.id), {
            preserveScroll: true,
        });
    };

    return (
        <SaleRow
            sale={request.sale}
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
                                Approve void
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
                {withDevice(request.requested_by, request.device)} asked to void
                it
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
