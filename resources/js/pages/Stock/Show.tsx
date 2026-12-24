import { Link, router, useForm } from '@inertiajs/react';
import { Fragment, useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import DateField from '@/components/DateField';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import LateTimes from '@/components/LateTimes';
import OfflineNotice from '@/components/OfflineNotice';
import SalesNav from '@/components/SalesNav';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from '@/components/ui/table';
import { WRITE_OFF_REASONS, withDevice } from '@/lib/labels';
import { stock, stockEntryReversals } from '@/lib/routes';
import type {
    ShopSummary,
    StockEntryRow,
    StockEntryType,
    StockRangeFields,
    StockRangeFilters,
    StockReport,
} from '@/types';

const TYPES: Record<StockEntryType, string> = {
    opening: 'Opening stock',
    stock_in: 'Stock in',
    sold: 'Sold',
    voided_back: 'Put back by voids',
    write_off: 'Written off',
    count: 'Count corrections',
    reversal: 'Reversals',
};

/** One product's stock over the shop's days: the totals by kind of entry and every entry, newest first (010 US3-5). */
export default function StockShow({
    shop,
    item,
    filters,
    fields,
    report,
    entries,
}: {
    shop: ShopSummary;
    item: { id: string; name: string; unit: string | null };
    filters: StockRangeFilters;
    fields: StockRangeFields;
    report: StockReport;
    entries: StockEntryRow[];
}) {
    const [now] = useState(() => Date.now());
    // They come in the order made, which the time alone does not give (013 AS6-6).
    const newest = [...entries].reverse();

    return (
        <>
            <SalesNav current="stock" />
            <div>
                <Link
                    href={stock.index.url(shop.id)}
                    className="inline-flex min-h-11 items-center text-sm text-muted-foreground underline-offset-4 hover:text-foreground hover:underline"
                >
                    ← All products
                </Link>
                <Heading
                    title={item.name}
                    description={`Stock${item.unit ? ` in ${item.unit} units` : ''} by the shop's calendar days.`}
                />
            </div>
            <OfflineNotice lastDay={filters.to} />
            <RangeForm
                action={stock.show.url(item.id)}
                filters={filters}
                fields={fields}
            />
            <Summary report={report} />
            {newest.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                    No stock entries on these days.
                </p>
            ) : (
                <div className="overflow-hidden rounded-xl border bg-card shadow-xs">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Time</TableHead>
                                <TableHead>Entry</TableHead>
                                <TableHead className="text-right">
                                    Change
                                </TableHead>
                                <TableHead>
                                    <span className="sr-only">Action</span>
                                </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {newest.map((row) => (
                                <EntryLine
                                    key={row.entry.id}
                                    row={row}
                                    tz={shop.time_zone}
                                    now={now}
                                />
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
        </>
    );
}

StockShow.layout = ({ item }: { item: { name: string } }) => ({
    title: `${item.name} stock`,
    section: 'sales',
});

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

const signed = (n: number) => (n < 0 ? `−${-n}` : `+${n}`);

function Summary({ report }: { report: StockReport }) {
    const lines = (Object.keys(TYPES) as StockEntryType[])
        .filter((t) => report.by_type[t] !== undefined)
        .map((t) => ({
            label: TYPES[t],
            value: signed(report.by_type[t] ?? 0),
        }));

    return (
        <section
            aria-labelledby="stock-summary"
            className="max-w-md rounded-xl border bg-card p-4 shadow-xs"
        >
            <h2 id="stock-summary" className="mb-3 text-base font-medium">
                Summary
            </h2>
            <dl className="grid grid-cols-[1fr_auto] gap-x-4 gap-y-2 text-sm">
                <dt>Opening</dt>
                <dd className="text-right tabular-nums">{report.opening}</dd>
                {lines.map((l) => (
                    <Fragment key={l.label}>
                        <dt className="text-muted-foreground">{l.label}</dt>
                        <dd className="text-right tabular-nums">{l.value}</dd>
                    </Fragment>
                ))}
                <dt className="text-muted-foreground">Missing</dt>
                <dd className="text-right tabular-nums">
                    {report.missing} · {report.missing_value.text}
                </dd>
                <dt className="text-muted-foreground">Surplus</dt>
                <dd className="text-right tabular-nums">
                    {report.surplus} · {report.surplus_value.text}
                </dd>
                <dt className="border-t pt-2 font-medium">Closing</dt>
                <dd className="border-t pt-2 text-right font-medium tabular-nums">
                    {report.closing}
                </dd>
            </dl>
        </section>
    );
}

/** The count's figures as worked out now, and the difference when counted if that was another. */
function countFacts({ entry, variance }: StockEntryRow): string {
    const now = variance ?? entry.delta;
    const counted = entry.counted ?? 0;
    const figures = `counted ${counted} of ${counted - now} expected`;

    return now === entry.delta
        ? figures
        : `${figures} · Was ${signed(entry.delta)} when counted`;
}

function facts(row: StockEntryRow): string | null {
    const { entry } = row;

    switch (entry.type) {
        case 'count':
            return countFacts(row);
        case 'write_off':
            return entry.reason && WRITE_OFF_REASONS[entry.reason];
        case 'sold':
            return 'Sale';
        case 'voided_back':
            return 'Void';
        default:
            return null;
    }
}

const detail = (row: StockEntryRow) =>
    [facts(row), row.entry.note].filter(Boolean).join(' · ');

function EntryLine({
    row,
    tz,
    now,
}: {
    row: StockEntryRow;
    tz: string;
    now: number;
}) {
    const { entry } = row;
    const [reversing, setReversing] = useState(false);
    const text = detail(row);
    const formId = `reverse-${entry.id}`;

    return (
        <>
            <TableRow>
                <TableCell className="align-top whitespace-normal">
                    <ShopTime
                        ms={entry.ts_ms}
                        tz={tz}
                        seconds={false}
                        showZone={false}
                        nowMs={now}
                    />
                    <LateTimes
                        ms={entry.ts_ms}
                        arrivedMs={row.arrived_ms}
                        certain={row.time_certain}
                    />
                </TableCell>
                <TableCell className="align-top whitespace-normal">
                    <span className="font-medium">{TYPES[entry.type]}</span>
                    {text && (
                        <span className="block text-muted-foreground">
                            {text}
                        </span>
                    )}
                    {row.recorded_by && (
                        <span className="block text-xs text-muted-foreground">
                            by {withDevice(row.recorded_by, row.device)}
                        </span>
                    )}
                </TableCell>
                <TableCell className="text-right align-top tabular-nums">
                    {signed(row.variance ?? entry.delta)}
                </TableCell>
                <TableCell className="text-right align-top">
                    {row.reversed ? (
                        <Badge variant="outline">Reversed</Badge>
                    ) : (
                        row.reversible && (
                            <Button
                                size="sm"
                                variant="outline"
                                className="min-h-11 md:min-h-8"
                                aria-expanded={reversing}
                                aria-controls={formId}
                                onClick={() => setReversing(!reversing)}
                            >
                                {reversing ? 'Close' : 'Reverse'}
                            </Button>
                        )
                    )}
                </TableCell>
            </TableRow>
            {reversing && row.reversible && !row.reversed && (
                <TableRow>
                    <TableCell colSpan={4} className="whitespace-normal">
                        <ReverseForm
                            id={formId}
                            entryId={entry.id}
                            onDone={() => setReversing(false)}
                        />
                    </TableCell>
                </TableRow>
            )}
        </>
    );
}

function ReverseForm({
    id,
    entryId,
    onDone,
}: {
    id: string;
    entryId: string;
    onDone: () => void;
}) {
    const form = useForm({ note: '' });
    const send = () =>
        form.post(stockEntryReversals.store.url(entryId), {
            preserveScroll: true,
            onSuccess: onDone,
        });

    return (
        <form
            id={id}
            onSubmit={(e) => e.preventDefault()}
            className="flex max-w-md flex-col gap-4 py-2"
        >
            <FormError errors={form.errors} />
            <Field
                id={`${id}-note`}
                label="Why is this entry wrong?"
                autoComplete="off"
                required
                value={form.data.note}
                onChange={(e) => form.setData('note', e.target.value)}
                error={form.errors.note}
            />
            <ConfirmButton
                title="Reverse this entry?"
                description="A reversal entry cancels its change to the stock. The entry stays in the history."
                confirmLabel="Reverse"
                busyLabel="Reversing…"
                processing={form.processing}
                variant="outline"
                className="self-start"
                onConfirm={send}
            >
                Reverse
            </ConfirmButton>
        </form>
    );
}
