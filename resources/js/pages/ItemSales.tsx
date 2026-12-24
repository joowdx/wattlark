import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import DateField from '@/components/DateField';
import Heading from '@/components/Heading';
import OfflineNotice from '@/components/OfflineNotice';
import SalesNav from '@/components/SalesNav';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Table,
    TableBody,
    TableCell,
    TableFooter,
    TableHead,
    TableHeader,
    TableRow,
} from '@/components/ui/table';
import AppLayout from '@/layouts/AppLayout';
import { ITEM_KINDS } from '@/lib/labels';
import { itemSales } from '@/lib/routes';
import type { ItemKind, Money, SharedProps } from '@/types';

type Row = {
    item_id: string;
    name: string;
    kind: ItemKind;
    quantity: number;
    amount: Money;
};

/** What each item sold over the shop's days, voided sales left out (003 AS4-5). */
export default function ItemSales({
    filters,
    fields,
    rows,
    total,
}: {
    filters: { from: string | null; to: string | null };
    fields: Partial<Record<'from' | 'to', string>>;
    rows: Row[];
    total: Money;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    const action = itemSales.index.url(shop.id);
    const [data, setData] = useState({
        from: filters.from ?? '',
        to: filters.to ?? '',
    });
    const [processing, setProcessing] = useState(false);

    return (
        <AppLayout title="Item totals" section="sales">
            <SalesNav current="items" />
            <Heading
                title="Item totals"
                description="How many of each item sold and for how much, by the shop's calendar days. Voided sales are left out."
            />
            <OfflineNotice lastDay={filters.to} />
            <form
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
                className="grid grid-cols-2 items-start gap-3 rounded-xl border bg-card p-4 shadow-xs md:flex md:flex-wrap md:items-end"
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
                        className="inline-flex min-h-11 items-center px-2 text-sm underline underline-offset-4 md:min-h-9"
                    >
                        Clear
                    </Link>
                </div>
            </form>
            {rows.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                    Nothing sold on these days.
                </p>
            ) : (
                <div className="overflow-hidden rounded-xl border bg-card shadow-xs">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Item</TableHead>
                                <TableHead className="text-right">
                                    Sold
                                </TableHead>
                                <TableHead className="text-right">
                                    Amount
                                </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {rows.map((r) => (
                                <TableRow key={r.item_id}>
                                    <TableCell>
                                        <span className="flex items-center gap-2">
                                            <span className="font-medium">
                                                {r.name}
                                            </span>
                                            <Badge variant="outline">
                                                {ITEM_KINDS[r.kind]}
                                            </Badge>
                                        </span>
                                    </TableCell>
                                    <TableCell className="text-right tabular-nums">
                                        {r.quantity}
                                    </TableCell>
                                    <TableCell className="text-right tabular-nums">
                                        {r.amount.text}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                        <TableFooter>
                            <TableRow>
                                <TableCell className="font-medium" colSpan={2}>
                                    Total
                                </TableCell>
                                <TableCell className="text-right tabular-nums">
                                    {total.text}
                                </TableCell>
                            </TableRow>
                        </TableFooter>
                    </Table>
                </div>
            )}
        </AppLayout>
    );
}
