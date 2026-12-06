import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import DateField from '@/components/DateField';
import Field from '@/components/Field';
import Heading from '@/components/Heading';
import SalesNav from '@/components/SalesNav';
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
import AppLayout from '@/layouts/AppLayout';
import { durationText } from '@/lib/time';
import { shifts as shiftRoutes } from '@/lib/routes';
import type { Money, SharedProps, ShiftSummary } from '@/types';

type Filters = {
    attendant: string | null;
    from: string | null;
    to: string | null;
};
type Totals = Record<
    'float' | 'cash' | 'gcash' | 'voided' | 'expected',
    Money
> &
    Record<'counted' | 'difference', Money | null>;

/** The filters that are set, for the address. */
function query(f: Record<string, string>): Record<string, string> {
    return Object.fromEntries(Object.entries(f).filter(([, v]) => v !== ''));
}

/**
 * The shop's shifts, newest first, with what each took and the sum of the listed ones (003 AS4-1,
 * AS4-2). The filters live in the address, so a filtered list can be bookmarked.
 */
export default function ShiftsIndex({
    filters,
    fields,
    attendants,
    shifts,
    totals,
}: {
    filters: Filters;
    fields: Partial<Record<'from' | 'to', string>>;
    attendants: { id: string; username: string }[];
    shifts: ShiftSummary[];
    totals: Totals;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;

    return (
        <AppLayout title="Shifts" section="sales">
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
            {shifts.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                    No shifts match these filters.
                </p>
            ) : (
                <ShiftTable
                    shifts={shifts}
                    totals={totals}
                    tz={shop.time_zone}
                />
            )}
        </AppLayout>
    );
}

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
    totals,
    tz,
}: {
    shifts: ShiftSummary[];
    totals: Totals;
    tz: string;
}) {
    const amounts = [
        'Cash',
        'GCash',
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
                        {amounts.map((a) => (
                            <TableHead key={a} className="text-right">
                                {a}
                            </TableHead>
                        ))}
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {shifts.map((s) => (
                        <TableRow key={s.id}>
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
                                                Open{' '}
                                                {durationText(s.age_ms ?? 0)}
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
                                    </span>
                                </div>
                            </TableCell>
                            <Amounts
                                row={[
                                    s.cash,
                                    s.gcash,
                                    s.voided,
                                    s.expected,
                                    s.counted,
                                    s.difference,
                                ]}
                            />
                        </TableRow>
                    ))}
                </TableBody>
                <TableFooter>
                    <TableRow>
                        <TableCell className="font-medium">
                            Total of{' '}
                            {shifts.length === 1
                                ? '1 shift'
                                : `${shifts.length} shifts`}
                        </TableCell>
                        <Amounts
                            row={[
                                totals.cash,
                                totals.gcash,
                                totals.voided,
                                totals.expected,
                                totals.counted,
                                totals.difference,
                            ]}
                        />
                    </TableRow>
                </TableFooter>
            </Table>
        </div>
    );
}

function Amounts({ row }: { row: (Money | null)[] }) {
    return row.map((m, i) => (
        <TableCell key={i} className="text-right tabular-nums">
            {m ? m.text : <span className="text-muted-foreground">—</span>}
        </TableCell>
    ));
}
