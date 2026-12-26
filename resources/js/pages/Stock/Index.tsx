import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import Choice from '@/components/Choice';
import DataTable from '@/components/DataTable';
import type { RowGroup } from '@/components/DataTable';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Named from '@/components/Named';
import OfflineNotice from '@/components/OfflineNotice';
import PackAmount from '@/components/PackAmount';
import Picture from '@/components/Picture';
import SalesPicture from '@/components/SalesPicture';
import StockRangeForm from '@/components/StockRangeForm';
import StockUnits from '@/components/StockUnits';
import SalesHeader from '@/components/SalesHeader';
import SectionHeading from '@/components/SectionHeading';
import { DayTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { counted } from '@/lib/labels';
import { stock, stockEntries } from '@/lib/routes';
import { PANEL } from '@/lib/look';
import { NOTHING_TYPED, amountText, typedUnits } from '@/lib/packs';
import { salesLayout } from '@/lib/sales';
import { newKey } from '@/lib/submitKey';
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
            <SalesHeader
                current="stock"
                title="Stock"
                picture={<SalesPicture page="stock" />}
                now={summary(rows)}
                about="Units on hand, and any missing or extra."
            />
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

StockIndex.layout = salesLayout('stock');

const pictureOf = ({ item }: StockRow) => ({
    kind: 'product' as const,
    icon: item.icon,
    colour: item.colour,
});

/** A product, a variant, or the name above the variants of one, which has no stock of its own. */
type Shown = { row: StockRow; group?: RowGroup };

/** The rows with the name of each item above its variants, which are together (025 AS3-1). */
const underNames = (rows: StockRow[]): Shown[] =>
    rows.flatMap((row, i): Shown[] => {
        const id = row.item.family?.id;

        if (!id) {
            return [{ row }];
        }

        const first = rows[i - 1]?.item.family?.id !== id;
        const last = rows[i + 1]?.item.family?.id !== id;

        return [
            ...(first ? [{ row, group: 'head' as const }] : []),
            { row, group: last ? 'last' : 'in' },
        ];
    });

/** `3 products · 1 low · 1 below zero · 1 retired`. */
function summary(rows: StockRow[]): string {
    const below = rows.filter((r) => r.item.below_zero).length;
    const low = rows.filter((r) => r.item.low && !r.item.below_zero).length;
    const products = (of: StockRow[]) =>
        new Set(of.map(({ item }) => item.family?.id ?? item.id)).size;
    const onSale = products(rows.filter((r) => !r.retired));
    const retired = products(rows) - onSale;

    return [
        counted(onSale, 'product'),
        low > 0 && `${low} low`,
        below > 0 && `${below} below zero`,
        retired > 0 && `${retired} retired`,
    ]
        .filter(Boolean)
        .join(' · ');
}

function StockTable({ rows, tz }: { rows: StockRow[]; tz: string }) {
    /** A figure of a product or a variant; the name above variants has none. */
    const only =
        (cell: (row: StockRow) => ReactNode) =>
        ({ row, group }: Shown) =>
            group === 'head' ? '' : cell(row);

    return (
        <DataTable
            label="Stock"
            rows={underNames(rows)}
            rowKey={({ row, group }) =>
                group === 'head' ? row.item.family!.id : row.item.id
            }
            group={({ group }) => group}
            columns={[
                {
                    key: 'product',
                    label: 'Product',
                    cell: (shown) => <Product {...shown} />,
                },
                {
                    key: 'on_hand',
                    label: 'On hand',
                    align: 'end',
                    cell: only(({ item }) => (
                        <StockUnits
                            units={item.on_hand}
                            unit={item.unit}
                            pack={item.pack ?? null}
                        />
                    )),
                },
                {
                    key: 'last_count',
                    label: 'Last count',
                    cell: only(({ item }) =>
                        item.last_count_ms === null ? (
                            'Never'
                        ) : (
                            <DayTime ms={item.last_count_ms} tz={tz} />
                        ),
                    ),
                },
                {
                    key: 'missing',
                    label: 'Missing',
                    align: 'end',
                    cell: only((r) => unitsWorth(r.missing, r.missing_value)),
                },
                {
                    key: 'surplus',
                    label: 'Surplus',
                    align: 'end',
                    cell: only((r) => unitsWorth(r.surplus, r.surplus_value)),
                },
                {
                    key: 'level',
                    label: 'Level',
                    cell: only(({ item }) => level(item)),
                },
            ]}
        />
    );
}

/** What a row is of; the name of a variant stands above it, so it says only its values. */
function Product({ row, group }: Shown) {
    const { id, name, family, values } = row.item;
    const link = (says: string) => (
        <Link
            href={stock.show.url(id)}
            aria-label={says === name ? undefined : name}
            className="inline-flex min-h-11 items-center wrap-anywhere underline-offset-4 hover:underline"
        >
            {says}
        </Link>
    );
    const retired = row.retired && <Badge variant="secondary">Retired</Badge>;

    if (family && group !== 'head') {
        return (
            <div className="flex items-center gap-2 pl-13.5 font-semibold phone:pl-0">
                {link(values?.join(', ') ?? name)}
                {retired}
            </div>
        );
    }

    return (
        <Named
            picture={<Picture {...pictureOf(row)} size={42} />}
            notes={family?.options.join(', ')}
        >
            <span className="flex flex-wrap items-center gap-x-2">
                {family ? family.name : link(name)}
                {!family && retired}
                {row.item.sold === 'not_sold' && (
                    <Badge variant="secondary">Not sold</Badge>
                )}
            </span>
        </Named>
    );
}

/** What is Not sold has no price, so its units have no value. */
function unitsWorth(count: number, value: Money | null) {
    return (
        <>
            {amountText(count, null)}
            <span className="block text-sm whitespace-nowrap text-muted-foreground">
                {value?.text ?? '–'}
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
        units: NOTHING_TYPED,
        reason: (reasons[0] ?? 'damaged') as WriteOffReason,
        note: '',
    });
    const { data, processing } = form;
    const errors = form.errors as Record<string, string | undefined>;
    const writeOff = data.type === 'write_off';
    const product = rows.find(({ item }) => item.id === data.item_id)?.item;
    const pack = product?.pack ?? null;

    form.transform((d) => ({
        submit_key: submitKey,
        type: d.type,
        entries: [
            {
                item_id: d.item_id,
                ...(d.type === 'count'
                    ? { counted: typedUnits(pack, d.units) }
                    : { quantity: typedUnits(pack, d.units) }),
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
                            onValueChange={(item_id) =>
                                form.setData({
                                    ...data,
                                    item_id,
                                    units: NOTHING_TYPED,
                                })
                            }
                            searchable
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
                                label: r.retired
                                    ? `${r.item.name} (retired)`
                                    : r.item.name,
                            }))}
                        />
                    </Field>
                    <PackAmount
                        id="stock-units"
                        label={UNITS_LABEL[data.type]}
                        unit={product?.unit ?? null}
                        pack={pack}
                        value={data.units}
                        onChange={(typed) => form.setData('units', typed)}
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
