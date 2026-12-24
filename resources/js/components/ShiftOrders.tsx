import DataTable from '@/components/DataTable';
import OrderLink from '@/components/OrderLink';
import SaleMarks from '@/components/SaleMarks';
import SectionHeading from '@/components/SectionHeading';
import { DayTime } from '@/components/ShopTime';
import { paidBy, withDevice } from '@/lib/labels';
import { paymentPhotos } from '@/lib/routes';
import type { EarlierPayment, Sale } from '@/types';

/** The shift's orders nobody had paid when it closed; none of it is in its money (014 FR-033). */
export function NotPaidOrders({
    title,
    sales,
    tz,
}: {
    title: string;
    sales: Sale[];
    tz: string;
}) {
    return (
        sales.length > 0 && (
            <section
                aria-labelledby="shift-not-paid"
                className="flex flex-col gap-4"
            >
                <SectionHeading
                    id="shift-not-paid"
                    note="Not in the money of this shift."
                >
                    {title}
                </SectionHeading>
                <DataTable
                    label={title}
                    rows={sales}
                    rowKey={(sale) => sale.id}
                    columns={[
                        {
                            key: 'order',
                            label: 'Order',
                            cell: ({ order }) =>
                                order && (
                                    <OrderLink
                                        order={{ ...order, name: null }}
                                    />
                                ),
                        },
                        {
                            key: 'sold',
                            label: 'Sold',
                            cell: (sale) => <DayTime ms={sale.ts_ms} tz={tz} />,
                        },
                        {
                            key: 'amount',
                            label: 'Amount',
                            align: 'end',
                            cell: (sale) => (
                                <span className="tabular-nums">
                                    {sale.total.text}
                                </span>
                            ),
                        },
                    ]}
                />
            </section>
        )
    );
}

/** The money taken here for orders sold elsewhere (014 FR-033). */
export function EarlierOrders({
    payments,
    tz,
}: {
    payments: EarlierPayment[];
    tz: string;
}) {
    return (
        payments.length > 0 && (
            <section
                aria-labelledby="shift-earlier"
                className="flex flex-col gap-4"
            >
                <SectionHeading id="shift-earlier">
                    Paid for earlier orders
                </SectionHeading>
                <DataTable
                    label="Paid for earlier orders"
                    rows={payments}
                    rowKey={({ payment }) => payment.id}
                    columns={[
                        {
                            key: 'order',
                            label: 'Order',
                            cell: ({ order, name }) => (
                                <OrderLink order={{ ...order, name }} />
                            ),
                        },
                        {
                            key: 'sold',
                            label: 'Sold',
                            cell: ({ sold_ms }) => (
                                <DayTime ms={sold_ms} tz={tz} />
                            ),
                        },
                        {
                            key: 'paid',
                            label: 'Paid',
                            cell: ({ payment }) => (
                                <DayTime ms={payment.ts_ms} tz={tz} />
                            ),
                        },
                        {
                            key: 'by',
                            label: 'Taken by',
                            cell: ({ payment }) => (
                                <span className="wrap-anywhere">
                                    {withDevice(payment.by, payment.device)}
                                </span>
                            ),
                        },
                        {
                            key: 'how',
                            label: 'How',
                            long: true,
                            cell: ({ payment }) => (
                                <span className="flex flex-wrap items-center gap-2 wrap-anywhere">
                                    {[
                                        paidBy(payment.method?.name),
                                        payment.reference,
                                    ]
                                        .filter(Boolean)
                                        .join(', ')}
                                    <SaleMarks
                                        brief
                                        sale={payment}
                                        id={payment.id}
                                        photos={paymentPhotos}
                                    />
                                </span>
                            ),
                        },
                        {
                            key: 'amount',
                            label: 'Amount',
                            align: 'end',
                            cell: ({ payment }) => (
                                <span className="tabular-nums">
                                    {payment.amount.text}
                                </span>
                            ),
                        },
                    ]}
                />
            </section>
        )
    );
}
