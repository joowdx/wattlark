import { Link } from '@inertiajs/react';
import { ChevronRightIcon, XIcon } from 'lucide-react';
import { useRef, useState } from 'react';
import ClosingTile from '@/components/ClosingTile';
import DataTable from '@/components/DataTable';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import LateTimes from '@/components/LateTimes';
import OfflineNotice from '@/components/OfflineNotice';
import { OverlayForm } from '@/components/OverlayForm';
import Picture from '@/components/Picture';
import StockRangeForm from '@/components/StockRangeForm';
import SalesHeader from '@/components/SalesHeader';
import SectionHeading from '@/components/SectionHeading';
import { DayTime } from '@/components/ShopTime';
import StatTile from '@/components/StatTile';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Collapsible } from '@/components/ui/collapsible';
import { FieldDescription } from '@/components/ui/field';
import UsedTile from '@/components/uses/UsedTile';
import { WRITE_OFF_REASONS, withDevice } from '@/lib/labels';
import { amountText, comesInText } from '@/lib/packs';
import { stock, stockEntryReversals } from '@/lib/routes';
import { salesLayout } from '@/lib/sales';
import { entryUseText } from '@/lib/usesText';
import type {
    Money,
    Pack,
    ShopSummary,
    StockEntryRow,
    StockEntryType,
    StockRangeFields,
    StockRangeFilters,
    StockReport,
    StockUse,
} from '@/types';

const TYPES: Record<StockEntryType, string> = {
    opening: 'Opening stock',
    stock_in: 'Stock in',
    sold: 'Sold',
    used: 'Used',
    voided_back: 'Put back by voids',
    write_off: 'Written off',
    count: 'Count corrections',
    reversal: 'Reversals',
};

type StockItem = {
    id: string;
    name: string;
    unit: string | null;
    icon: string | null;
    colour: number | null;
    pack?: Pack | null;
};

/** One product's stock over the shop's days: the totals by kind of entry and every entry, newest first (010 US3-5). */
export default function StockShow({
    shop,
    item,
    filters,
    fields,
    report,
    used = [],
    entries,
}: {
    shop: ShopSummary;
    item: StockItem;
    filters: StockRangeFilters;
    fields: StockRangeFields;
    report: StockReport;
    /** What each item used of it (027). */
    used?: StockUse[];
    entries: StockEntryRow[];
}) {
    /** The entry whose reverse form is open. */
    const [reversing, setReversing] = useState<string | null>(null);
    /** The item whose use the entries are limited to. */
    const [user, setUser] = useState<string | null>(null);
    const by = used.find(({ item_id }) => item_id === user);
    const shown = by
        ? entries.filter(({ entry }) => entry.used_by_id === by.item_id)
        : entries;
    const section = useRef<HTMLElement>(null);
    const showEntries = (item_id: string | null) => {
        setUser(item_id);
        section.current?.focus();
    };

    return (
        <>
            <SalesHeader
                current="stock"
                title={item.name}
                picture={
                    <Picture
                        kind="product"
                        icon={item.icon}
                        colour={item.colour}
                    />
                }
                now={item.unit ? `Stock in ${item.unit} units` : 'Stock'}
                about="What came in, went out and was counted."
            />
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
            <Summary
                report={report}
                item={item}
                used={used}
                shown={by?.item_id ?? null}
                onShow={showEntries}
            />
            <section
                ref={section}
                tabIndex={-1}
                aria-labelledby="stock-entries"
                className="flex flex-col gap-4 outline-none"
            >
                <SectionHeading
                    id="stock-entries"
                    note={
                        by
                            ? `Used by ${by.name}. Newest first.`
                            : 'Newest first.'
                    }
                    actions={
                        by && (
                            <Button
                                type="button"
                                variant="outline"
                                onClick={() => showEntries(null)}
                            >
                                <XIcon data-icon="inline-start" />
                                Show all
                            </Button>
                        )
                    }
                >
                    Entries
                </SectionHeading>
                {shown.length === 0 ? (
                    <Empty>No stock entries on these days.</Empty>
                ) : (
                    <EntryTable
                        rows={shown}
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

StockShow.layout = ({ item }: { item: { name: string } }) =>
    salesLayout('stock', `${item.name} stock`);

const signed = (n: number) => `${n < 0 ? '' : '+'}${amountText(n, null)}`;

function Summary({
    report,
    item: { unit, pack = null },
    used,
    shown,
    onShow,
}: {
    report: StockReport;
    item: StockItem;
    used: StockUse[];
    /** The id of the item whose entries are shown; null while all are. */
    shown: string | null;
    onShow: (item_id: string | null) => void;
}) {
    const changes = (Object.keys(TYPES) as StockEntryType[]).filter(
        (t) => report.by_type[t] !== undefined,
    );

    return (
        <section
            aria-labelledby="stock-summary"
            className="flex flex-col gap-4"
        >
            <SectionHeading
                id="stock-summary"
                note={pack && comesInText(pack, unit)}
            >
                Summary
            </SectionHeading>
            <Collapsible className="flex flex-col gap-3">
                <dl className="grid [grid-auto-flow:dense] grid-cols-[repeat(auto-fit,minmax(8.75rem,1fr))] gap-3 phone:grid-cols-2">
                    <StatTile
                        label="Opening"
                        value={amountText(report.opening, null)}
                    />
                    {changes.map((t) =>
                        t === 'used' ? (
                            <UsedTile
                                key={t}
                                units={report.by_type.used ?? 0}
                                used={used}
                                unit={unit}
                                shown={shown}
                                onShow={onShow}
                            />
                        ) : (
                            <StatTile
                                key={t}
                                label={TYPES[t]}
                                value={signed(report.by_type[t] ?? 0)}
                            />
                        ),
                    )}
                    <StatTile
                        label="Missing"
                        value={amountText(report.missing, null)}
                    >
                        <Worth value={report.missing_value} />
                    </StatTile>
                    <StatTile
                        label="Surplus"
                        value={amountText(report.surplus, null)}
                    >
                        <Worth value={report.surplus_value} />
                    </StatTile>
                    <ClosingTile
                        units={report.closing}
                        unit={unit}
                        pack={pack}
                    />
                </dl>
            </Collapsible>
        </section>
    );
}

/** What is Not sold has no price, so its units have no value. */
function Worth({ value }: { value: Money | null }) {
    return (
        <dd className="mt-1 text-sm text-muted-foreground">
            {value?.text ?? '–'}
        </dd>
    );
}

/** The count's figures as worked out now, and the difference when counted if that was another. */
function countFacts({ entry, variance }: StockEntryRow): string {
    const now = variance ?? entry.delta;
    const counted = entry.counted ?? 0;
    const figures = `counted ${amountText(counted, null)} of ${amountText(counted - now, null)} expected`;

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
            if (row.with) {
                return `Sale, with ${row.with}`;
            }

            return row.package ? `Sale, in ${row.package}` : 'Sale';
        case 'voided_back':
            return 'Void';
        default:
            return null;
    }
}

const detail = (row: StockEntryRow) =>
    [entryUseText(row.entry) ?? facts(row), row.entry.note]
        .filter(Boolean)
        .join(' · ');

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
                    key: 'sale',
                    label: 'Sale',
                    align: 'end',
                    cell: ({ sale_url }) =>
                        sale_url && (
                            <Button
                                asChild
                                variant="ghost"
                                className="-mr-2.5 gap-1 px-2.5 phone:mr-0 phone:-ml-2.5"
                            >
                                <Link href={sale_url}>
                                    Go to the sale
                                    <ChevronRightIcon />
                                </Link>
                            </Button>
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
