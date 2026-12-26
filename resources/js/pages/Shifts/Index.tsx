import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import DateField from '@/components/DateField';
import DataTable from '@/components/DataTable';
import type { Column } from '@/components/DataTable';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import Filters from '@/components/Filters';
import Initial from '@/components/Initial';
import {
    MethodFigure,
    TakenFigure,
    ofMethod,
    tookText,
} from '@/components/MethodTotals';
import Named from '@/components/Named';
import OfflineNotice from '@/components/OfflineNotice';
import SalesHeader from '@/components/SalesHeader';
import SalesPicture from '@/components/SalesPicture';
import ShiftNotes from '@/components/ShiftNotes';
import { ShiftLateTimes } from '@/components/ShiftSummary';
import { DayTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { counted } from '@/lib/labels';
import { salesLayout } from '@/lib/sales';
import { durationText } from '@/lib/time';
import { cn } from '@/lib/utils';
import { noShiftSales, shifts as shiftRoutes } from '@/lib/routes';
import type {
    MethodTotal,
    Money,
    NoShiftRow,
    PaymentFilters,
    SharedProps,
    ShiftSummary,
} from '@/types';

type FilterValues = {
    attendant: string | null;
    from: string | null;
    to: string | null;
};
type Totals = Record<'float' | 'cash' | 'voided' | 'expected', Money> &
    Record<'counted' | 'difference', Money | null> & { methods: MethodTotal[] };

/** Shifts by when they opened and no-shift sales by the last of them, newest first. */
type Line =
    { at: number; shift: ShiftSummary } | { at: number; noShift: NoShiftRow };

function lines(shifts: ShiftSummary[], noShift: NoShiftRow[]): Line[] {
    return [
        ...shifts.map((s) => ({ at: s.opened_ms, shift: s })),
        ...noShift.map((n) => ({ at: n.last_ms, noShift: n })),
    ].sort((a, b) => b.at - a.at);
}

/** The filters that are set, for the address. */
function query(f: Record<string, string>): Record<string, string> {
    return Object.fromEntries(Object.entries(f).filter(([, v]) => v !== ''));
}

/**
 * The shop's shifts, newest first, with what each took and the sum of the listed ones (003 AS4-1,
 * AS4-2), and the owner's sales of each day made with no shift open (011 AS2-6). The filters live in
 * the address, so a filtered list can be bookmarked.
 */
export default function ShiftsIndex({
    filters,
    fields,
    attendants,
    shifts,
    no_shift,
    totals,
}: {
    filters: FilterValues;
    fields: Partial<Record<'from' | 'to', string>>;
    attendants: { id: string; username: string }[];
    shifts: ShiftSummary[];
    no_shift: NoShiftRow[];
    totals: Totals;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;

    return (
        <>
            <SalesHeader
                current="shifts"
                title="Shifts"
                picture={<SalesPicture page="shifts" />}
                now={`${counted(shifts.length, 'shift')} · newest first`}
                about="What each attendant took, shift by shift."
            />
            <FilterForm
                key={JSON.stringify(filters)}
                shopId={shop.id}
                filters={filters}
                fields={fields}
                attendants={attendants}
            />
            <OfflineNotice lastDay={filters.to} />
            {shifts.length + no_shift.length === 0 ? (
                <Empty>No shifts match these filters.</Empty>
            ) : (
                <ShiftTable
                    shifts={shifts}
                    noShift={no_shift}
                    shopId={shop.id}
                    totals={totals}
                    filters={filters}
                    tz={shop.time_zone}
                />
            )}
        </>
    );
}

ShiftsIndex.layout = salesLayout('shifts');

function FilterForm({
    shopId,
    filters,
    fields,
    attendants,
}: {
    shopId: string;
    filters: FilterValues;
    fields: Partial<Record<'from' | 'to', string>>;
    attendants: { id: string; username: string }[];
}) {
    const [data, setData] = useState({
        attendant: filters.attendant ?? '',
        from: filters.from ?? '',
        to: filters.to ?? '',
    });
    const [processing, setProcessing] = useState(false);
    const action = shiftRoutes.index.url(shopId);

    return (
        <Filters
            action={action}
            method="get"
            onSubmit={(e) => {
                e.preventDefault();
                router.get(action, query(data), {
                    onStart: () => setProcessing(true),
                    onFinish: () => setProcessing(false),
                });
            }}
        >
            <Field
                id="filter-attendant"
                label="Opened by"
                className="col-span-2 min-[821px]:w-48"
            >
                <Choice
                    id="filter-attendant"
                    name="attendant"
                    value={data.attendant}
                    onValueChange={(v) =>
                        setData({ ...data, attendant: String(v) })
                    }
                    options={[
                        { value: '', label: 'Anyone' },
                        ...attendants.map((a) => ({
                            value: a.id,
                            label: a.username,
                        })),
                    ]}
                />
            </Field>
            <DateField
                id="filter-from"
                name="from"
                label="From"
                value={data.from}
                onChange={(from) => setData({ ...data, from })}
                error={fields.from}
            />
            <DateField
                id="filter-to"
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
    );
}

function ShiftTable({
    shifts,
    noShift,
    shopId,
    totals,
    filters,
    tz,
}: {
    shifts: ShiftSummary[];
    noShift: NoShiftRow[];
    shopId: string;
    totals: Totals;
    filters: FilterValues;
    tz: string;
}) {
    const rows = lines(shifts, noShift);
    const money = (key: Amount, label: string): Column<Line> => ({
        key,
        label,
        align: 'end',
        cell: (l) =>
            amount('shift' in l ? l.shift[key] : noShiftAmount(l, key)),
        foot: amount(totals[key]),
    });
    const listed = { of: 'shifts', ...filters };
    // The total has every method that any row has.
    const methods = totals.methods.map((m): Column<Line> => ({
        key: m.id,
        label: m.name,
        align: 'end',
        cell: (l) => (
            <MethodFigure
                total={ofMethod(
                    ('shift' in l ? l.shift : l.noShift).methods,
                    m.id,
                )}
                within={paymentsOf(l)}
            />
        ),
        foot: <MethodFigure total={m} within={listed} />,
    }));

    return (
        <DataTable
            label="Shifts"
            rows={rows}
            rowKey={(l) =>
                'shift' in l
                    ? l.shift.id
                    : `${l.noShift.date} ${l.noShift.owner_id}`
            }
            columns={[
                {
                    key: 'shift',
                    label: 'Shift',
                    cell: (l) =>
                        'shift' in l ? (
                            <ShiftName s={l.shift} tz={tz} />
                        ) : (
                            <NoShiftName n={l.noShift} shopId={shopId} />
                        ),
                    foot: `Total of ${shifts.length === 1 ? '1 shift' : `${shifts.length} shifts`}${noShift.length > 0 ? ' and sales with no shift' : ''}`,
                },
                {
                    key: 'cash',
                    label: 'Cash',
                    align: 'end',
                    cell: (l) => (
                        <TakenFigure
                            method="cash"
                            total={('shift' in l ? l.shift : l.noShift).cash}
                            within={paymentsOf(l)}
                        />
                    ),
                    foot: (
                        <TakenFigure
                            method="cash"
                            total={totals.cash}
                            within={listed}
                        />
                    ),
                },
                ...methods,
                money('voided', 'Voided'),
                money('expected', 'Expected'),
                {
                    ...money('counted', 'Counted'),
                    cell: (l) =>
                        'shift' in l && l.shift.closed_ms === null ? (
                            <span className="font-semibold text-good">
                                Open
                            </span>
                        ) : (
                            amount('shift' in l ? l.shift.counted : null)
                        ),
                },
                money('difference', 'Difference'),
            ]}
        />
    );
}

/** The filters for the payments that a line adds up. */
const paymentsOf = (l: Line): Partial<PaymentFilters> =>
    'shift' in l
        ? { shift: l.shift.id }
        : { day: l.noShift.date, owner: l.noShift.owner_id };

type Amount = 'voided' | 'expected' | 'counted' | 'difference';

/** No float and no count: this money was never in a drawer (011 AS2-6). */
function noShiftAmount(
    { noShift }: { noShift: NoShiftRow },
    key: Amount,
): Money | null {
    return key === 'voided' ? noShift.voided : null;
}

function amount(m: Money | null) {
    return m ? (
        <span
            className={cn(
                'whitespace-nowrap',
                m.minor < 0 && 'text-destructive',
            )}
        >
            {m.text}
        </span>
    ) : (
        <span className="text-muted-foreground">—</span>
    );
}

const LINK =
    'inline-flex min-h-11 items-center underline-offset-4 hover:underline';

function ShiftName({ s, tz }: { s: ShiftSummary; tz: string }) {
    const time = (ms: number) => <DayTime ms={ms} tz={tz} />;

    return (
        <Named
            picture={<Initial name={s.attendant} />}
            notes={
                <>
                    <span className="flex flex-wrap items-center gap-1.5">
                        {s.closed_ms === null ? (
                            <>Open {durationText(s.age_ms ?? 0)}</>
                        ) : (
                            <>
                                Closed by {s.closed_by}, {time(s.closed_ms)}
                            </>
                        )}
                        {s.clock_flag && (
                            <Badge variant="outline">
                                Clock changed during shift
                            </Badge>
                        )}
                        {s.adjustment && (
                            <Badge variant="outline">
                                Changed after closing
                            </Badge>
                        )}
                    </span>
                    {s.after_closing.count > 0 && (
                        <span>
                            {`Made after closing, in the total only: ${tookText(s.after_closing.cash, s.after_closing.methods)}`}
                        </span>
                    )}
                    <ShiftLateTimes shift={s} />
                    <ShiftNotes shift={s} tz={tz} />
                </>
            }
        >
            <Link href={shiftRoutes.show.url(s.id)} className={LINK}>
                <span>
                    {s.attendant}, {time(s.opened_ms)}
                </span>
            </Link>
        </Named>
    );
}

function NoShiftName({ n, shopId }: { n: NoShiftRow; shopId: string }) {
    return (
        <Named
            picture={<Initial name={n.owner} />}
            notes={`${n.sales === 1 ? '1 sale' : `${n.sales} sales`} by ${n.owner}`}
        >
            <Link
                href={`${noShiftSales.show.url(shopId, n.date)}?owner=${n.owner_id}`}
                className={LINK}
            >
                No shift, {n.date}
            </Link>
        </Named>
    );
}
