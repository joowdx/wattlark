import { useForm, usePage } from '@inertiajs/react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import LateTimes from '@/components/LateTimes';
import OwnerMark from '@/components/OwnerMark';
import SalesNav from '@/components/SalesNav';
import { VoidNote } from '@/components/SaleVoid';
import SaleMarks from '@/components/SaleMarks';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import { paidBy, withDevice } from '@/lib/labels';
import { voidDecisions } from '@/lib/routes';
import type { SharedProps, VoidRequestRow } from '@/types';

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
            <SalesNav current="voids" />
            <section
                aria-labelledby="voids-pending"
                className="flex flex-col gap-4"
            >
                <Heading
                    id="voids-pending"
                    title="Waiting for you"
                    description="An approved void takes the sale out of its shift's totals. A rejected one keeps it."
                />
                {pending.length === 0 && (
                    <p className="text-sm text-muted-foreground">
                        No void requests are waiting.
                    </p>
                )}
                {pending.map((r) => (
                    <PendingRequest key={r.id} request={r} tz={tz} />
                ))}
            </section>
            {decided.length > 0 && (
                <section
                    aria-labelledby="voids-decided"
                    className="flex flex-col gap-4"
                >
                    <Heading
                        id="voids-decided"
                        variant="small"
                        title="Answered"
                    />
                    <ul className="divide-y overflow-hidden rounded-xl border bg-card shadow-xs">
                        {decided.map((r) => (
                            <li
                                key={r.id}
                                className="flex flex-col gap-1 px-4 py-3"
                            >
                                <SaleLine request={r} tz={tz} />
                                <VoidNote info={r} />
                            </li>
                        ))}
                    </ul>
                </section>
            )}
        </>
    );
}

VoidRequests.layout = { title: 'Voids', section: 'sales' };

function SaleLine({ request, tz }: { request: VoidRequestRow; tz: string }) {
    const { sale, decision } = request;

    return (
        <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-2">
                <span className="font-medium tabular-nums">
                    {sale.total.text}
                </span>
                <Badge variant="outline">{paidBy(sale.method?.name)}</Badge>
                <SaleMarks brief sale={sale} id={sale.id} />
                {decision && (
                    <Badge
                        variant={
                            decision.outcome === 'approve'
                                ? 'destructive'
                                : 'secondary'
                        }
                    >
                        {decision.outcome === 'approve' ? 'Voided' : 'Rejected'}
                    </Badge>
                )}
                {decision?.outcome === 'approve' && request.after_close && (
                    <Badge variant="outline">Adjustment after close</Badge>
                )}
            </div>
            <span className="text-sm text-muted-foreground">
                Sold by {withDevice(sale.recorded_by, sale.device)}
                {sale.by_owner && (
                    <>
                        {' '}
                        <OwnerMark />
                    </>
                )}
                ,{' '}
                <ShopTime
                    ms={sale.ts_ms}
                    tz={tz}
                    seconds={false}
                    showZone={false}
                />
                <LateTimes
                    ms={sale.ts_ms}
                    arrivedMs={sale.arrived_ms}
                    certain={sale.time_certain}
                />
            </span>
        </div>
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
    const lines = request.sale.lines
        .map((l) => `${l.quantity} × ${l.item_name}`)
        .join(', ');

    return (
        <Card>
            <CardHeader>
                <CardTitle>
                    <SaleLine request={request} tz={tz} />
                </CardTitle>
                <CardDescription>{lines}</CardDescription>
            </CardHeader>
            <CardContent className="flex flex-col gap-4">
                <VoidNote info={request} />
                <FormError errors={form.errors} />
                <Field
                    id={`void-note-${request.id}`}
                    label="Note (optional)"
                    hint="The attendant sees it with your answer."
                    autoComplete="off"
                    value={form.data.note}
                    onChange={(e) => form.setData('note', e.target.value)}
                    error={form.errors.note}
                />
                <div className="flex flex-wrap gap-2">
                    <Button
                        type="button"
                        variant="destructive"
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
            </CardContent>
        </Card>
    );
}
