import { Link, router, usePage } from '@inertiajs/react';
import { ChevronRightIcon } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import DateField from '@/components/DateField';
import DataTable from '@/components/DataTable';
import type { RowGroup } from '@/components/DataTable';
import Empty from '@/components/Empty';
import Filters from '@/components/Filters';
import Named from '@/components/Named';
import OfflineNotice from '@/components/OfflineNotice';
import Picture from '@/components/Picture';
import SalesHeader from '@/components/SalesHeader';
import SalesPicture from '@/components/SalesPicture';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { ITEM_KINDS, counted } from '@/lib/labels';
import { itemSales, withFilters } from '@/lib/routes';
import { salesLayout } from '@/lib/sales';
import { cn } from '@/lib/utils';
import type { ItemKind, Money, SharedProps } from '@/types';

type Row = {
    item_id: string;
    name: string;
    kind: ItemKind;
    icon: string | null;
    colour: number | null;
    quantity: number;
    /** How many of them were taken with another item (024). */
    as_add_on: number;
    amount: Money;
    /** How much of it nobody paid yet (014 FR-034). */
    unpaid: Money;
    /** What was in a package, with the shares of its money. */
    items?: Row[];
    /** What was sold of each variant of an item, and of it without one (025 AS6-3, AS6-4). */
    variants?: Row[];
};

/** A row of the table; `inside` is the package or the item with variants that was opened to it. */
type Shown = Row & { inside?: Row; group?: RowGroup };

/** Packages as they were sold, or broken down into their items. */
const VIEWS = { sold: 'As sold', items: 'By item' };
type View = keyof typeof VIEWS;

/**
 * What each item sold over the shop's days, voided sales left out (003 AS4-5), with packages in one
 * of two views (018 US5).
 */
export default function ItemSales({
    filters,
    view,
    fields,
    rows,
    total,
    unpaid,
}: {
    filters: { from: string | null; to: string | null };
    view: View;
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
    const [open, setOpen] = useState<string[]>([]);
    const shown = rows.flatMap((r): Shown[] =>
        open.includes(r.item_id) ? opened(r) : [r],
    );
    const shares =
        view === 'items' ? rows.length > 0 : shown.some((r) => r.inside?.items);
    // The first view needs no name in the address.
    const inAddress = (v: View) => (v === 'items' ? { view: v } : {});
    const filled = (values: Record<string, string | null>) =>
        Object.fromEntries(Object.entries(values).filter(([, v]) => v));
    const showView = (v: View) =>
        router.get(
            action,
            { ...filled(filters), ...inAddress(v) },
            { preserveState: true, preserveScroll: true },
        );
    const toggle = (id: string) =>
        setOpen(
            open.includes(id) ? open.filter((o) => o !== id) : [...open, id],
        );

    return (
        <>
            <SalesHeader
                current="items"
                title="Items"
                picture={<SalesPicture page="items" />}
                now={`${counted(rows.length, 'item')} · ${total.text}`}
                about="What sold and for how much, without voids."
            />
            <OfflineNotice lastDay={filters.to} />
            <Filters
                action={action}
                method="get"
                onSubmit={(e) => {
                    e.preventDefault();
                    router.get(
                        action,
                        { ...filled(data), ...inAddress(view) },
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
                        href={withFilters(action, inAddress(view))}
                        className="inline-flex min-h-11 items-center px-2 underline underline-offset-4"
                    >
                        Clear
                    </Link>
                </div>
                <ToggleGroup
                    type="single"
                    variant="outline"
                    aria-label="Count"
                    value={view}
                    onValueChange={(v) => v && showView(v as View)}
                    className="col-span-2"
                >
                    {Object.entries(VIEWS).map(([value, name]) => (
                        <ToggleGroupItem
                            key={value}
                            value={value}
                            className="h-11 px-4 data-[state=on]:text-primary data-[state=on]:inset-ring-2 data-[state=on]:inset-ring-primary"
                        >
                            {name}
                        </ToggleGroupItem>
                    ))}
                </ToggleGroup>
            </Filters>
            {rows.length === 0 ? (
                <Empty>Nothing sold on these days.</Empty>
            ) : (
                <DataTable
                    label="Items sold"
                    rows={shown}
                    rowKey={(r) =>
                        [r.inside?.item_id, r.item_id, r.name].join('/')
                    }
                    group={(r) => r.group}
                    columns={[
                        {
                            key: 'item',
                            label: 'Item',
                            cell: (r) => (
                                <ItemCell
                                    row={r}
                                    open={open.includes(r.item_id)}
                                    onToggle={() => toggle(r.item_id)}
                                />
                            ),
                            foot: 'Total',
                        },
                        {
                            key: 'sold',
                            label: 'Sold',
                            align: 'end',
                            cell: (r) => figure(r, r.quantity),
                        },
                        {
                            key: 'amount',
                            label: 'Amount',
                            align: 'end',
                            cell: (r) => figure(r, r.amount.text),
                            foot: total.text,
                        },
                        ...(unpaid.minor > 0
                            ? [
                                  {
                                      key: 'unpaid',
                                      label: 'Not paid yet',
                                      align: 'end' as const,
                                      cell: (r: Shown) =>
                                          figure(r, r.unpaid.text),
                                      foot: unpaid.text,
                                  },
                              ]
                            : []),
                    ]}
                />
            )}
            {shares && (
                <p className="text-sm text-muted-foreground">
                    {view === 'items'
                        ? 'The money of packages is shared over their items'
                        : 'The amounts inside a package are its price shared over its items'}
                    , worked out from the prices then, not charged.
                </p>
            )}
        </>
    );
}

/** The row with what is inside it under it. */
const opened = (row: Row): Shown[] => [
    { ...row, group: row.variants && 'head' },
    ...(row.items ?? []).map((item) => ({ ...item, inside: row })),
    ...(row.variants ?? []).map((variant, i, all) => ({
        ...variant,
        inside: row,
        group: i === all.length - 1 ? ('last' as const) : ('in' as const),
    })),
];

/** An item, a package or an item with variants with the button that opens it, or what is inside. */
function ItemCell({
    row,
    open,
    onToggle,
}: {
    row: Shown;
    open: boolean;
    onToggle: () => void;
}) {
    if (row.inside?.variants) {
        return (
            <span className="block pl-13.5 font-semibold wrap-anywhere phone:pl-0">
                {row.name}
            </span>
        );
    }

    return (
        <div
            className={cn(
                'flex items-center gap-2',
                row.inside ? 'pl-13 phone:pl-6' : 'phone:justify-between',
            )}
        >
            <Named
                picture={
                    <Picture
                        kind={row.kind}
                        icon={row.icon}
                        colour={row.colour}
                        size={row.inside ? 32 : 42}
                    />
                }
                notes={
                    !row.inside &&
                    [
                        ITEM_KINDS[row.kind],
                        row.as_add_on > 0 && `${row.as_add_on} as an add-on`,
                    ]
                        .filter(Boolean)
                        .join(' · ')
                }
            >
                {row.name}
            </Named>
            {(row.items ?? row.variants) && (
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-expanded={open}
                    aria-label={`${row.variants ? 'Variants of' : 'What was in'} ${row.name}`}
                    onClick={onToggle}
                >
                    <ChevronRightIcon
                        className={cn(
                            'transition-transform',
                            open && 'rotate-90',
                        )}
                    />
                </Button>
            )}
        </div>
    );
}

/** What is inside is part of the row above, so its figures stand back. */
const figure = (row: Shown, value: ReactNode) =>
    row.inside ? <span className="text-muted-foreground">{value}</span> : value;

ItemSales.layout = salesLayout('items');
