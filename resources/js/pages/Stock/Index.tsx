import { Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import DateField from '@/components/DateField';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import OfflineNotice from '@/components/OfflineNotice';
import SalesNav from '@/components/SalesNav';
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
import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from '@/components/ui/table';
import AppLayout from '@/layouts/AppLayout';
import { stock, stockEntries } from '@/lib/routes';
import type {
    ShopSummary,
    StockRangeFields,
    StockRangeFilters,
    StockRow,
    WriteOffReason,
} from '@/types';

type Submission = 'stock_in' | 'write_off' | 'count';

const SUBMISSIONS: Record<Submission, string> = {
    stock_in: 'Stock in',
    write_off: 'Write-off',
    count: 'Count',
};

const UNITS_LABEL: Record<Submission, string> = {
    stock_in: 'Units received',
    write_off: 'Units written off',
    count: 'Units on the shelf',
};

const REASONS: Record<WriteOffReason, string> = {
    damaged: 'Damaged',
    expired: 'Expired',
    shop_use: 'Shop use',
    other: 'Other',
};

/** Each product's stock at the shop, what went missing or turned up over the days, and the form to record stock (010 US3-5). */
export default function StockIndex({
    shop,
    filters,
    fields,
    rows,
    reasons,
}: {
    shop: ShopSummary;
    filters: StockRangeFilters;
    fields: StockRangeFields;
    rows: StockRow[];
    reasons: WriteOffReason[];
}) {
    const [now] = useState(() => Date.now());

    return (
        <AppLayout title="Stock" section="sales">
            <SalesNav current="stock" />
            <Heading
                title="Stock"
                description="Units on hand for each product, and what went missing or turned up over the shop's calendar days."
            />
            <OfflineNotice lastDay={filters.to} />
            <RangeForm
                action={stock.index.url(shop.id)}
                filters={filters}
                fields={fields}
            />
            {rows.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                    No products yet. Add one on the price list.
                </p>
            ) : (
                <>
                    <div className="overflow-hidden rounded-xl border bg-card shadow-xs">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Product</TableHead>
                                    <TableHead className="text-right">
                                        On hand
                                    </TableHead>
                                    <TableHead className="hidden sm:table-cell">
                                        Last count
                                    </TableHead>
                                    <TableHead className="text-right">
                                        Missing
                                    </TableHead>
                                    <TableHead className="text-right">
                                        Surplus
                                    </TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {rows.map((r) => (
                                    <StockLine
                                        key={r.item.id}
                                        row={r}
                                        tz={shop.time_zone}
                                        now={now}
                                    />
                                ))}
                            </TableBody>
                        </Table>
                    </div>
                    <RecordStock
                        shopId={shop.id}
                        rows={rows}
                        reasons={reasons}
                    />
                </>
            )}
        </AppLayout>
    );
}

function RangeForm({
    action,
    filters,
    fields,
}: {
    action: string;
    filters: StockRangeFilters;
    fields: StockRangeFields;
}) {
    const [data, setData] = useState({
        from: filters.from ?? '',
        to: filters.to ?? '',
    });
    const [processing, setProcessing] = useState(false);

    return (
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
                id="stock-from"
                name="from"
                label="From"
                value={data.from}
                onChange={(from) => setData({ ...data, from })}
                error={fields.from}
            />
            <DateField
                id="stock-to"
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
    );
}

function StockLine({
    row,
    tz,
    now,
}: {
    row: StockRow;
    tz: string;
    now: number;
}) {
    const { item } = row;
    const lastCount =
        item.last_count_ms === null ? (
            'Never'
        ) : (
            <ShopTime
                ms={item.last_count_ms}
                tz={tz}
                seconds={false}
                showZone={false}
                nowMs={now}
            />
        );

    return (
        <TableRow>
            <TableCell className="whitespace-normal">
                <span className="flex flex-wrap items-center gap-x-2 gap-y-1">
                    <Link
                        href={stock.show.url(item.id)}
                        className="inline-flex min-h-11 items-center font-medium underline-offset-4 hover:underline md:min-h-0"
                    >
                        {item.name}
                    </Link>
                    {item.below_zero ? (
                        <Badge variant="destructive">Below zero</Badge>
                    ) : (
                        item.low && <Badge variant="secondary">Low</Badge>
                    )}
                </span>
                <span className="block text-xs text-muted-foreground sm:hidden">
                    Counted {lastCount}
                </span>
            </TableCell>
            <TableCell className="text-right tabular-nums">
                {item.on_hand}
                {item.unit && (
                    <span className="block text-xs text-muted-foreground">
                        {item.unit}
                    </span>
                )}
            </TableCell>
            <TableCell className="hidden text-muted-foreground sm:table-cell">
                {lastCount}
            </TableCell>
            <TableCell className="text-right tabular-nums">
                {row.missing}
                <span className="block text-xs text-muted-foreground">
                    {row.missing_value.text}
                </span>
            </TableCell>
            <TableCell className="text-right tabular-nums">
                {row.surplus}
                <span className="block text-xs text-muted-foreground">
                    {row.surplus_value.text}
                </span>
            </TableCell>
        </TableRow>
    );
}

const newKey = () => crypto.randomUUID();

/** A count left empty is sent as nothing rather than 0, so it is refused instead of zeroing the shelf. */
const units = (text: string) => (text.trim() === '' ? null : Number(text));

function RecordStock({
    shopId,
    rows,
    reasons,
}: {
    shopId: string;
    rows: StockRow[];
    reasons: WriteOffReason[];
}) {
    const [submitKey, setSubmitKey] = useState(newKey);
    const form = useForm({
        type: 'stock_in' as Submission,
        item_id: rows[0]?.item.id ?? '',
        units: '',
        reason: (reasons[0] ?? 'damaged') as WriteOffReason,
        note: '',
    });
    const { data, processing } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const writeOff = data.type === 'write_off';

    form.transform((d) => ({
        submit_key: submitKey,
        type: d.type,
        entries: [
            {
                item_id: d.item_id,
                ...(d.type === 'count'
                    ? { counted: units(d.units) }
                    : { quantity: units(d.units) }),
                ...(d.type === 'write_off'
                    ? { reason: d.reason, note: d.note.trim() || null }
                    : {}),
            },
        ],
    }));

    const submit = (e: React.SyntheticEvent<HTMLFormElement>) => {
        e.preventDefault();
        form.post(stockEntries.store.url(shopId), {
            preserveScroll: true,
            onSuccess: () => {
                form.reset();
                setSubmitKey(newKey());
            },
        });
    };

    return (
        <Card className="max-w-md">
            <CardHeader>
                <CardTitle>
                    <h2 id="record-stock">Record stock</h2>
                </CardTitle>
                <CardDescription>
                    Units received, written off, or counted on the shelf.
                </CardDescription>
            </CardHeader>
            <CardContent>
                <form
                    onSubmit={submit}
                    aria-labelledby="record-stock"
                    className="flex flex-col gap-6"
                >
                    <FormError errors={errors} />
                    {[errors.entries, errors.submit_key].map(
                        (message) =>
                            message && (
                                <p
                                    key={message}
                                    className="text-sm text-red-600 dark:text-red-400"
                                >
                                    {message}
                                </p>
                            ),
                    )}
                    <Field id="stock-type" label="Record" error={errors.type}>
                        <Choice
                            id="stock-type"
                            value={data.type}
                            onValueChange={(t) =>
                                form.setData('type', t as Submission)
                            }
                            aria-invalid={errors.type ? true : undefined}
                            aria-describedby={
                                errors.type ? 'stock-type-error' : undefined
                            }
                            options={Object.entries(SUBMISSIONS).map(
                                ([value, label]) => ({ value, label }),
                            )}
                        />
                    </Field>
                    <Field
                        id="stock-item"
                        label="Product"
                        error={errors['entries.0.item_id']}
                    >
                        <Choice
                            id="stock-item"
                            value={data.item_id}
                            onValueChange={(id) => form.setData('item_id', id)}
                            aria-invalid={
                                errors['entries.0.item_id'] ? true : undefined
                            }
                            aria-describedby={
                                errors['entries.0.item_id']
                                    ? 'stock-item-error'
                                    : undefined
                            }
                            options={rows.map((r) => ({
                                value: r.item.id,
                                label: r.item.name,
                            }))}
                        />
                    </Field>
                    <Field
                        id="stock-units"
                        label={UNITS_LABEL[data.type]}
                        inputMode="numeric"
                        autoComplete="off"
                        value={data.units}
                        onChange={(e) => form.setData('units', e.target.value)}
                        error={
                            data.type === 'count'
                                ? errors['entries.0.counted']
                                : errors['entries.0.quantity']
                        }
                    />
                    {writeOff && (
                        <>
                            <Field
                                id="stock-reason"
                                label="Reason"
                                error={errors['entries.0.reason']}
                            >
                                <Choice
                                    id="stock-reason"
                                    value={data.reason}
                                    onValueChange={(r) =>
                                        form.setData(
                                            'reason',
                                            r as WriteOffReason,
                                        )
                                    }
                                    aria-invalid={
                                        errors['entries.0.reason']
                                            ? true
                                            : undefined
                                    }
                                    aria-describedby={
                                        errors['entries.0.reason']
                                            ? 'stock-reason-error'
                                            : undefined
                                    }
                                    options={reasons.map((r) => ({
                                        value: r,
                                        label: REASONS[r],
                                    }))}
                                />
                            </Field>
                            <Field
                                id="stock-note"
                                label={
                                    data.reason === 'other'
                                        ? 'Note (required for Other)'
                                        : 'Note (optional)'
                                }
                                autoComplete="off"
                                required={data.reason === 'other'}
                                value={data.note}
                                onChange={(e) =>
                                    form.setData('note', e.target.value)
                                }
                                error={errors['entries.0.note']}
                            />
                        </>
                    )}
                    <Button
                        type="submit"
                        className="self-start"
                        disabled={processing}
                        aria-busy={processing || undefined}
                    >
                        {processing ? 'Saving…' : 'Record'}
                    </Button>
                </form>
            </CardContent>
        </Card>
    );
}
