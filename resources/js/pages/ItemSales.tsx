import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import DateField from '@/components/DateField';
import DataTable from '@/components/DataTable';
import Empty from '@/components/Empty';
import Filters from '@/components/Filters';
import Mosaic from '@/components/Mosaic';
import Named from '@/components/Named';
import OfflineNotice from '@/components/OfflineNotice';
import PageHeader from '@/components/PageHeader';
import Picture from '@/components/Picture';
import SalesTabs from '@/components/SalesTabs';
import { Button } from '@/components/ui/button';
import { ITEM_KINDS } from '@/lib/labels';
import { itemSales } from '@/lib/routes';
import type { ItemKind, Money, SharedProps } from '@/types';

type Row = {
    item_id: string;
    name: string;
    kind: ItemKind;
    icon: string | null;
    colour: number | null;
    quantity: number;
    amount: Money;
    /** How much of it nobody paid yet (014 FR-034). */
    unpaid: Money;
};

/** What each item sold over the shop's days, voided sales left out (003 AS4-5). */
export default function ItemSales({
    filters,
    fields,
    rows,
    total,
    unpaid,
}: {
    filters: { from: string | null; to: string | null };
    fields: Partial<Record<'from' | 'to', string>>;
    rows: Row[];
    total: Money;
    unpaid: Money;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    const action = itemSales.index.url(shop.id);
    const [data, setData] = useState({
        from: filters.from ?? '',
        to: filters.to ?? '',
    });
    const [processing, setProcessing] = useState(false);

    return (
        <>
            <PageHeader
                label="Sales"
                title="Item totals"
                picture={rows.length > 0 && <Mosaic of={rows} />}
            >
                How many of each item sold and for how much, by the shop's
                calendar days. Voided sales are left out.
            </PageHeader>
            <SalesTabs current="items" />
            <OfflineNotice lastDay={filters.to} />
            <Filters
                action={action}
                method="get"
                onSubmit={(e) => {
                    e.preventDefault();
                    router.get(
                        action,
                        Object.fromEntries(
                            Object.entries(data).filter(([, v]) => v !== ''),
                        ),
                        {
                            onStart: () => setProcessing(true),
                            onFinish: () => setProcessing(false),
                        },
                    );
                }}
            >
                <DateField
                    id="items-from"
                    name="from"
                    label="From"
                    value={data.from}
                    onChange={(from) => setData({ ...data, from })}
                    error={fields.from}
                />
                <DateField
                    id="items-to"
                    name="to"
                    label="To"
                    value={data.to}
                    onChange={(to) => setData({ ...data, to })}
                    error={fields.to}
                />
                <div className="col-span-2 flex items-center gap-3">
                    <Button
                        type="submit"
                        variant="outline"
                        disabled={processing}
                        aria-busy={processing || undefined}
                    >
                        Show
                    </Button>
                    <Link
                        href={action}
                        className="inline-flex min-h-11 items-center px-2 underline underline-offset-4"
                    >
                        Clear
                    </Link>
                </div>
            </Filters>
            {rows.length === 0 ? (
                <Empty>Nothing sold on these days.</Empty>
            ) : (
                <DataTable
                    label="Item totals"
                    rows={rows}
                    rowKey={(r) => r.item_id}
                    columns={[
                        {
                            key: 'item',
                            label: 'Item',
                            cell: (r) => (
                                <Named
                                    picture={
                                        <Picture
                                            kind={r.kind}
                                            icon={r.icon}
                                            colour={r.colour}
                                            size={42}
                                        />
                                    }
                                    notes={ITEM_KINDS[r.kind]}
                                >
                                    {r.name}
                                </Named>
                            ),
                            foot: 'Total',
                        },
                        {
                            key: 'sold',
                            label: 'Sold',
                            align: 'end',
                            cell: (r) => r.quantity,
                        },
                        {
                            key: 'amount',
                            label: 'Amount',
                            align: 'end',
                            cell: (r) => r.amount.text,
                            foot: total.text,
                        },
                        ...(unpaid.minor > 0
                            ? [
                                  {
                                      key: 'unpaid',
                                      label: 'Not paid yet',
                                      align: 'end' as const,
                                      cell: (r: Row) => r.unpaid.text,
                                      foot: unpaid.text,
                                  },
                              ]
                            : []),
                    ]}
                />
            )}
        </>
    );
}

ItemSales.layout = {
    title: 'Item totals',
    section: 'sales',
    tint: '#7A1B4C',
};
