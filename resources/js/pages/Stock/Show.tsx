import { Link } from '@inertiajs/react';
import { useState } from 'react';
import DataTable from '@/components/DataTable';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import LateTimes from '@/components/LateTimes';
import OfflineNotice from '@/components/OfflineNotice';
import { OverlayForm } from '@/components/OverlayForm';
import PageHeader from '@/components/PageHeader';
import Picture from '@/components/Picture';
import StockRangeForm from '@/components/StockRangeForm';
import SalesTabs from '@/components/SalesTabs';
import SectionHeading from '@/components/SectionHeading';
import { DayTime } from '@/components/ShopTime';
import StatTile from '@/components/StatTile';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { FieldDescription } from '@/components/ui/field';
import { WRITE_OFF_REASONS, withDevice } from '@/lib/labels';
import { stock, stockEntryReversals } from '@/lib/routes';
import type {
    Money,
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
    item: {
        id: string;
        name: string;
        unit: string | null;
        icon: string | null;
        colour: number | null;
    };
    filters: StockRangeFilters;
    fields: StockRangeFields;
    report: StockReport;
    entries: StockEntryRow[];
}) {
    // They come in the order made, which the time alone does not give (013 AS6-6).
    const newest = [...entries].reverse();
    /** The entry whose reverse form is open. */
    const [reversing, setReversing] = useState<string | null>(null);

    return (
        <>
            <PageHeader
                label="Sales"
                title={item.name}
                picture={
                    <Picture
                        kind="product"
                        icon={item.icon}
                        colour={item.colour}
                    />
                }
            >
                {`Stock${item.unit ? ` in ${item.unit} units` : ''} by the shop's calendar days.`}
            </PageHeader>
            <SalesTabs current="stock" />
            <Link
                href={stock.index.url(shop.id)}
                className="inline-flex min-h-11 items-center self-start underline-offset-4 hover:underline"
            >
                ← All products
            </Link>
            <OfflineNotice lastDay={filters.to} />
            <StockRangeForm
                action={stock.show.url(item.id)}
                filters={filters}
                fields={fields}
            />
            <Summary report={report} />
            <section
                aria-labelledby="stock-entries"
                className="flex flex-col gap-4"
            >
                <SectionHeading id="stock-entries" note="Newest first.">
                    Entries
                </SectionHeading>
                {newest.length === 0 ? (
                    <Empty>No stock entries on these days.</Empty>
                ) : (
                    <EntryTable
                        rows={newest}
                        tz={shop.time_zone}
                        onReverse={setReversing}
                    />
                )}
            </section>
            {reversing && (
                <ReverseEntry
                    entryId={reversing}
                    item={item.name}
                    onClose={() => setReversing(null)}
                />
            )}
        </>
    );
}

StockShow.layout = ({ item }: { item: { name: string } }) => ({
    title: `${item.name} stock`,
    section: 'sales',
    tint: '#0D5A4D',
});

const signed = (n: number) => (n < 0 ? `−${-n}` : `+${n}`);

function Summary({ report }: { report: StockReport }) {
    const changes = (Object.keys(TYPES) as StockEntryType[]).filter(
        (t) => report.by_type[t] !== undefined,
    );

    return (
        <section
            aria-labelledby="stock-summary"
            className="flex flex-col gap-4"
        >
            <SectionHeading id="stock-summary">Summary</SectionHeading>
            <dl className="grid grid-cols-[repeat(auto-fit,minmax(8.75rem,1fr))] gap-3 phone:grid-cols-2">
                <StatTile label="Opening" value={report.opening} />
                {changes.map((t) => (
                    <StatTile
                        key={t}
                        label={TYPES[t]}
                        value={signed(report.by_type[t] ?? 0)}
                    />
                ))}
                <StatTile label="Missing" value={report.missing}>
                    <Worth value={report.missing_value} />
                </StatTile>
                <StatTile label="Surplus" value={report.surplus}>
                    <Worth value={report.surplus_value} />
                </StatTile>
                <StatTile label="Closing" value={report.closing} />
            </dl>
        </section>
    );
}

function Worth({ value }: { value: Money }) {
    return <dd className="mt-1 text-sm text-muted-foreground">{value.text}</dd>;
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

function EntryTable({
    rows,
    tz,
    onReverse,
}: {
    rows: StockEntryRow[];
    tz: string;
    onReverse: (entryId: string) => void;
}) {
    return (
        <DataTable
            label="Entries"
            rows={rows}
            rowKey={(row) => row.entry.id}
            columns={[
                {
                    key: 'entry',
                    label: 'Entry',
                    cell: (row) => <EntryFacts row={row} />,
                },
                {
                    key: 'time',
                    label: 'Time',
                    cell: (row) => (
                        <>
                            <DayTime ms={row.entry.ts_ms} tz={tz} />
                            <LateTimes
                                ms={row.entry.ts_ms}
                                arrivedMs={row.arrived_ms}
                                certain={row.time_certain}
                            />
                        </>
                    ),
                },
                {
                    key: 'change',
                    label: 'Change',
                    align: 'end',
                    cell: (row) => (
                        <span className="text-xl font-bold">
                            {signed(row.variance ?? row.entry.delta)}
                        </span>
                    ),
                },
                {
                    key: 'action',
                    label: 'Action',
                    align: 'end',
                    cell: (row) => entryAction(row, onReverse),
                },
            ]}
        />
    );
}

function EntryFacts({ row }: { row: StockEntryRow }) {
    const text = detail(row);

    return (
        <>
            <span className="font-semibold">{TYPES[row.entry.type]}</span>
            {text && (
                <span className="block text-sm font-normal text-muted-foreground">
                    {text}
                </span>
            )}
            {row.recorded_by && (
                <span className="block text-sm font-normal text-muted-foreground">
                    by {withDevice(row.recorded_by, row.device)}
                </span>
            )}
        </>
    );
}

function entryAction(row: StockEntryRow, onReverse: (id: string) => void) {
    if (row.reversed) {
        return <Badge variant="outline">Reversed</Badge>;
    }

    return row.reversible ? (
        <Button
            size="sm"
            variant="outline"
            onClick={() => onReverse(row.entry.id)}
        >
            Reverse
        </Button>
    ) : null;
}

/** Asks why an entry is wrong, over the page, and reverses it (016 AS4-5). */
function ReverseEntry({
    entryId,
    item,
    onClose,
}: {
    entryId: string;
    item: string;
    onClose: () => void;
}) {
    return (
        <FormOverlay title={`Reverse stock entry of ${item}`} onClose={onClose}>
            <OverlayForm
                form={stockEntryReversals.store.form(entryId)}
                save="Reverse"
                saving="Reversing…"
                destructive
            >
                {({ errors }) => (
                    <>
                        <FieldDescription>
                            A reversal entry cancels its change to the stock.
                            The entry stays in the history.
                        </FieldDescription>
                        <Field
                            id={`reverse-${entryId}-note`}
                            name="note"
                            label="Why is this entry wrong?"
                            autoComplete="off"
                            error={errors.note}
                        />
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}
