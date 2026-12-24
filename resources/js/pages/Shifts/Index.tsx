import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import DateField from '@/components/DateField';
import Field from '@/components/Field';
import Heading from '@/components/Heading';
import { MethodFigure, ofMethod, tookText } from '@/components/MethodTotals';
import OfflineNotice from '@/components/OfflineNotice';
import SalesNav from '@/components/SalesNav';
import ShiftNotes from '@/components/ShiftNotes';
import { ShiftLateTimes } from '@/components/ShiftSummary';
import { ShopTime } from '@/components/ShopTime';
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
import { durationText } from '@/lib/time';
import { noShiftSales, shifts as shiftRoutes } from '@/lib/routes';
import type {
    MethodSalesFilters,
    MethodTotal,
    Money,
    NoShiftRow,
    SharedProps,
    ShiftSummary,
} from '@/types';

type Filters = {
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
 * AS4-2), and the owner's sales of each day made with no shift open (011 AS2-6). The filters live in the address, so a filtered list can be bookmarked.
 */
export default function ShiftsIndex({
    filters,
    fields,
    attendants,
    shifts,
    no_shift,
    totals,
}: {
    filters: Filters;
    fields: Partial<Record<'from' | 'to', string>>;
    attendants: { id: string; username: string }[];
    shifts: ShiftSummary[];
    no_shift: NoShiftRow[];
    totals: Totals;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;

    return (
        <>
            <SalesNav current="shifts" />
            <Heading
                title="Shifts"
                description="Every shift with its sales, newest first. Open one to see each sale and void."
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
                <p className="text-sm text-muted-foreground">
                    No shifts match these filters.
                </p>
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

ShiftsIndex.layout = { title: 'Shifts', section: 'sales' };

function FilterForm({
    shopId,
    filters,
    fields,
    attendants,
}: {
    shopId: string;
    filters: Filters;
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
        <form
            action={action}
            method="get"
            onSubmit={(e) => {
                e.preventDefault();
                router.get(action, query(data), {
                    onStart: () => setProcessing(true),
                    onFinish: () => setProcessing(false),
                });
            }}
            className="grid grid-cols-2 items-start gap-3 rounded-xl border bg-card p-4 shadow-xs md:flex md:flex-wrap md:items-end"
        >
            <Field
                id="filter-attendant"
                label="Opened by"
                className="col-span-2"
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
                    className="inline-flex min-h-11 items-center px-2 text-sm underline underline-offset-4 md:min-h-9"
                >
                    Clear
                </Link>
            </div>
        </form>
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
    filters: Filters;
    tz: string;
}) {
    // The total has every method that any row has.
    const columns = totals.methods;
    const amounts = [
        'Cash',
        ...columns.map((m) => m.name),
        'Voided',
        'Expected',
        'Counted',
        'Difference',
    ];

    return (
        <div className="overflow-hidden rounded-xl border bg-card shadow-xs">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>Shift</TableHead>
                        {amounts.map((a, i) => (
                            <TableHead key={i} className="text-right">
                                {a}
                            </TableHead>
                        ))}
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {lines(shifts, noShift).map((l) =>
                        'shift' in l ? (
                            <ShiftLine
                                key={l.shift.id}
                                s={l.shift}
                                columns={columns}
                                tz={tz}
                            />
                        ) : (
                            <NoShiftLine
                                key={`${l.noShift.date} ${l.noShift.owner_id}`}
                                n={l.noShift}
                                columns={columns}
                                shopId={shopId}
                            />
                        ),
                    )}
                </TableBody>
                <TableFooter>
                    <TableRow>
                        <TableCell className="font-medium">
                            Total of{' '}
                            {shifts.length === 1
                                ? '1 shift'
                                : `${shifts.length} shifts`}
                            {noShift.length > 0 && ' and sales with no shift'}
                        </TableCell>
                        <Amounts
                            row={totals}
                            columns={columns}
                            within={filters}
                        />
                    </TableRow>
                </TableFooter>
            </Table>
        </div>
    );
}

function ShiftLine({
    s,
    columns,
    tz,
}: {
    s: ShiftSummary;
    columns: MethodTotal[];
    tz: string;
}) {
    return (
        <TableRow>
            <TableCell>
                <div className="flex flex-col gap-1">
                    <Link
                        href={shiftRoutes.show.url(s.id)}
                        className="inline-flex min-h-11 items-center gap-1 font-medium underline underline-offset-4"
                    >
                        {s.attendant},{' '}
                        <ShopTime
                            ms={s.opened_ms}
                            tz={tz}
                            seconds={false}
                            showZone={false}
                        />
                    </Link>
                    <span className="flex flex-wrap items-center gap-1 text-xs text-muted-foreground">
                        {s.closed_ms === null ? (
                            <Badge variant="secondary">
                                Open {durationText(s.age_ms ?? 0)}
                            </Badge>
                        ) : (
                            <>
                                Closed by {s.closed_by},{' '}
                                <ShopTime
                                    ms={s.closed_ms}
                                    tz={tz}
                                    seconds={false}
                                    showZone={false}
                                />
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
                        <span className="text-xs whitespace-normal text-muted-foreground">
                            {`Made after closing, in the total only: ${tookText(s.after_closing.cash, s.after_closing.methods)}`}
                        </span>
                    )}
                    <ShiftLateTimes shift={s} />
                    <ShiftNotes shift={s} tz={tz} className="text-xs" />
                </div>
            </TableCell>
            <Amounts row={s} columns={columns} within={{ shift: s.id }} />
        </TableRow>
    );
}

/** No float and no count: this money was never in a drawer (011 AS2-6). */
function NoShiftLine({
    n,
    columns,
    shopId,
}: {
    n: NoShiftRow;
    columns: MethodTotal[];
    shopId: string;
}) {
    return (
        <TableRow>
            <TableCell>
                <div className="flex flex-col gap-1">
                    <Link
                        href={`${noShiftSales.show.url(shopId, n.date)}?owner=${n.owner_id}`}
                        className="inline-flex min-h-11 items-center gap-1 font-medium underline underline-offset-4"
                    >
                        No shift, {n.date}
                    </Link>
                    <span className="text-xs text-muted-foreground">
                        {n.sales === 1 ? '1 sale' : `${n.sales} sales`} by{' '}
                        {n.owner}
                    </span>
                </div>
            </TableCell>
            <Amounts
                row={n}
                columns={columns}
                within={{ day: n.date, owner: n.owner_id }}
            />
        </TableRow>
    );
}

type AmountsRow = Pick<Totals, 'cash' | 'methods' | 'voided'> &
    Partial<Pick<Totals, 'expected' | 'counted' | 'difference'>>;

function Amounts({
    row,
    columns,
    within,
}: {
    row: AmountsRow;
    columns: MethodTotal[];
    /** The sales that the row adds up. */
    within: Partial<MethodSalesFilters>;
}) {
    const cells = [
        amount(row.cash),
        ...columns.map((m) => (
            <MethodFigure total={ofMethod(row.methods, m.id)} within={within} />
        )),
        amount(row.voided),
        amount(row.expected),
        amount(row.counted),
        amount(row.difference),
    ];

    return cells.map((cell, i) => (
        <TableCell key={i} className="text-right tabular-nums">
            {cell}
        </TableCell>
    ));
}

const amount = (money: Money | null | undefined) =>
    money ? money.text : <span className="text-muted-foreground">—</span>;
