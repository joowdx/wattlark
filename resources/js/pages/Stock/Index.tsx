import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import DataTable from '@/components/DataTable';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Mosaic from '@/components/Mosaic';
import Named from '@/components/Named';
import OfflineNotice from '@/components/OfflineNotice';
import PageHeader from '@/components/PageHeader';
import Picture from '@/components/Picture';
import StockRangeForm from '@/components/StockRangeForm';
import SalesTabs from '@/components/SalesTabs';
import SectionHeading from '@/components/SectionHeading';
import { DayTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import { stock, stockEntries } from '@/lib/routes';
import { PANEL } from '@/lib/look';
import { cn } from '@/lib/utils';
import type {
    Money,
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
    return (
        <>
            <PageHeader
                label="Sales"
                title="Stock"
                picture={rows.length > 0 && <Mosaic of={rows.map(pictureOf)} />}
            >
                <p>{summary(rows)}</p>
                <p className="mt-1 max-w-2xl text-sm">
                    Units on hand for each product, and what went missing or
                    turned up over the shop's calendar days.
                </p>
            </PageHeader>
            <SalesTabs current="stock" />
            <OfflineNotice lastDay={filters.to} />
            <StockRangeForm
                action={stock.index.url(shop.id)}
                filters={filters}
                fields={fields}
            />
            {rows.length === 0 ? (
                <Empty>No products yet. Add one on the price list.</Empty>
            ) : (
                <>
                    <Button asChild className="self-start min-[1400px]:hidden">
                        <a href="#record-stock">Record stock</a>
                    </Button>
                    <div className="grid items-start gap-6 min-[1400px]:grid-cols-[minmax(0,1fr)_23rem]">
                        <StockTable rows={rows} tz={shop.time_zone} />
                        <RecordStock
                            shopId={shop.id}
                            rows={rows}
                            reasons={reasons}
                        />
                    </div>
                </>
            )}
        </>
    );
}

StockIndex.layout = { title: 'Stock', section: 'sales', tint: '#0D5A4D' };

const pictureOf = ({ item }: StockRow) => ({
    kind: 'product' as const,
    icon: item.icon,
    colour: item.colour,
});

/** `3 products · 1 low · 1 below zero`. */
function summary(rows: StockRow[]): string {
    const below = rows.filter((r) => r.item.below_zero).length;
    const low = rows.filter((r) => r.item.low && !r.item.below_zero).length;

    return [
        rows.length === 1 ? '1 product' : `${rows.length} products`,
        low > 0 && `${low} low`,
        below > 0 && `${below} below zero`,
    ]
        .filter(Boolean)
        .join(' · ');
}

function StockTable({ rows, tz }: { rows: StockRow[]; tz: string }) {
    return (
        <DataTable
            label="Stock"
            rows={rows}
            rowKey={(r) => r.item.id}
            columns={[
                {
                    key: 'product',
                    label: 'Product',
                    cell: (r) => (
                        <Named
                            picture={<Picture {...pictureOf(r)} size={42} />}
                        >
                            <Link
                                href={stock.show.url(r.item.id)}
                                className="inline-flex min-h-11 items-center underline-offset-4 hover:underline"
                            >
                                {r.item.name}
                            </Link>
                        </Named>
                    ),
                },
                {
                    key: 'on_hand',
                    label: 'On hand',
                    align: 'end',
                    cell: ({ item }) => (
                        <>
                            <span className="text-xl font-bold">
                                {item.on_hand}
                            </span>
                            {item.unit && (
                                <span className="text-sm text-muted-foreground">
                                    {' '}
                                    {item.unit}
                                </span>
                            )}
                        </>
                    ),
                },
                {
                    key: 'last_count',
                    label: 'Last count',
                    cell: ({ item }) =>
                        item.last_count_ms === null ? (
                            'Never'
                        ) : (
                            <DayTime ms={item.last_count_ms} tz={tz} />
                        ),
                },
                {
                    key: 'missing',
                    label: 'Missing',
                    align: 'end',
                    cell: (r) => unitsWorth(r.missing, r.missing_value),
                },
                {
                    key: 'surplus',
                    label: 'Surplus',
                    align: 'end',
                    cell: (r) => unitsWorth(r.surplus, r.surplus_value),
                },
                {
                    key: 'level',
                    label: 'Level',
                    cell: ({ item }) => level(item),
                },
            ]}
        />
    );
}

function unitsWorth(count: number, value: Money) {
    return (
        <>
            {count}
            <span className="block text-sm whitespace-nowrap text-muted-foreground">
                {value.text}
            </span>
        </>
    );
}

function level(item: StockRow['item']) {
    if (item.below_zero) {
        return (
            <span className="font-semibold text-destructive">Below zero</span>
        );
    }

    return item.low ? (
        <span className="font-semibold text-warning">Low</span>
    ) : null;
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
        <section className={cn(PANEL, 'flex flex-col gap-5')}>
            <SectionHeading
                id="record-stock"
                note="Units received, written off, or counted on the shelf."
            >
                Record stock
            </SectionHeading>
            <form
                onSubmit={submit}
                aria-labelledby="record-stock"
                className="flex flex-col gap-5"
            >
                <FormError errors={errors} />
                {[errors.entries, errors.submit_key].map(
                    (message) =>
                        message && (
                            <p
                                key={message}
                                className="text-sm font-semibold text-destructive"
                            >
                                {message}
                            </p>
                        ),
                )}
                <div className="grid gap-5 min-[821px]:grid-cols-2 min-[1400px]:grid-cols-1">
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
                </div>
                <Button
                    type="submit"
                    className="self-start"
                    disabled={processing}
                    aria-busy={processing || undefined}
                >
                    {processing ? 'Saving…' : 'Record'}
                </Button>
            </form>
        </section>
    );
}
