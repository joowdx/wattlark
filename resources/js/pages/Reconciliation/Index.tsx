import { usePage } from '@inertiajs/react';
import Heading from '@/components/Heading';
import ReconciliationFilter from '@/components/ReconciliationFilter';
import type { ReconciliationFilters } from '@/components/ReconciliationFilter';
import ReconciliationRows from '@/components/ReconciliationRows';
import SalesNav from '@/components/SalesNav';
import StretchList from '@/components/StretchList';
import { ShopTime } from '@/components/ShopTime';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import AppLayout from '@/layouts/AppLayout';
import type {
    MachineRow,
    NoShiftCycles,
    ReconciliationPeriod,
    ReconciliationTotals,
    SharedProps,
    Stretch,
} from '@/types';

function title(period: ReconciliationPeriod): string {
    return period.kind === 'shift'
        ? `${period.attendant}'s shift against the machines`
        : 'Sales against the machines';
}

function Totals({ totals }: { totals: ReconciliationTotals }) {
    const mismatched =
        totals.by_verdict.more_counted + totals.by_verdict.more_sold;

    return (
        <dl className="grid grid-cols-3 gap-3 rounded-xl border bg-card p-4 shadow-xs">
            <div>
                <dt className="text-sm text-muted-foreground">Sold</dt>
                <dd className="text-2xl font-semibold tabular-nums">
                    {totals.sold}
                </dd>
            </div>
            <div>
                <dt className="text-sm text-muted-foreground">Counted</dt>
                <dd className="text-2xl font-semibold tabular-nums">
                    {totals.at_least
                        ? `at least ${totals.counted}`
                        : totals.counted}
                </dd>
            </div>
            <div>
                <dt className="text-sm text-muted-foreground">Do not match</dt>
                <dd className="text-2xl font-semibold tabular-nums">
                    {mismatched}
                </dd>
            </div>
        </dl>
    );
}

/** Cycles no shift owns: listed per machine, apart from every shift's counts (004 AS3-3). */
function NoShiftList({ list, tz }: { list: NoShiftCycles[]; tz: string }) {
    return (
        <section
            aria-labelledby="no-shift"
            className="flex flex-col gap-2 rounded-xl border bg-card p-4 shadow-xs"
        >
            <h2 id="no-shift" className="font-medium">
                Counted with no shift open
            </h2>
            <ul className="flex flex-col gap-2 text-sm">
                {list.map((n) => (
                    <li key={n.machine_id} data-no-shift={n.name}>
                        <span className="font-medium">{n.name}</span>:{' '}
                        {n.count === 1 ? '1 cycle' : `${n.count} cycles`}, from{' '}
                        {n.times_ms.map((ms, i) => (
                            <span key={ms}>
                                {i > 0 && ', '}
                                <ShopTime ms={ms} tz={tz} seconds={false} />
                            </span>
                        ))}
                    </li>
                ))}
            </ul>
        </section>
    );
}

/**
 * Sales against what the plugs counted, per machine (004 US1, US3): one shift, or the shifts of
 * some days. Disagreements come first. Every verdict is worded by the server.
 */
export default function ReconciliationIndex({
    period,
    attendants,
    rows,
    shop_stretches,
    no_shift,
    totals,
    open,
    shop_id,
    grace_minutes,
    filters,
    fields = {},
}: {
    period: ReconciliationPeriod;
    attendants: { id: string; username: string }[];
    rows: MachineRow[];
    shop_stretches: Stretch[];
    no_shift: NoShiftCycles[];
    totals: ReconciliationTotals;
    open: boolean;
    shop_id: string;
    grace_minutes: number;
    filters?: ReconciliationFilters;
    fields?: Partial<Record<'from' | 'to' | 'attendant', string>>;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;

    return (
        <AppLayout title={title(period)} section="sales">
            <SalesNav
                current={period.kind === 'days' ? 'machines' : 'shifts'}
            />
            <Heading
                title={title(period)}
                description={
                    period.kind === 'shift' ? (
                        <>
                            Opened{' '}
                            <ShopTime
                                ms={period.opened_ms}
                                tz={tz}
                                seconds={false}
                            />
                            {period.closed_ms !== null && (
                                <>
                                    , closed{' '}
                                    <ShopTime
                                        ms={period.closed_ms}
                                        tz={tz}
                                        seconds={false}
                                    />
                                </>
                            )}
                            .
                        </>
                    ) : undefined
                }
            />
            {filters && (
                <ReconciliationFilter
                    shopId={shop_id}
                    filters={filters}
                    fields={fields}
                    attendants={attendants}
                />
            )}
            {open && (
                <Alert>
                    <AlertTitle>Still running</AlertTitle>
                    <AlertDescription>
                        These numbers will change.
                    </AlertDescription>
                </Alert>
            )}
            {shop_stretches.length > 0 && (
                <Alert>
                    <AlertTitle>No plug could be read for a while</AlertTitle>
                    <AlertDescription>
                        <p>Every machine's count is at least what is shown.</p>
                        <StretchList stretches={shop_stretches} tz={tz} />
                    </AlertDescription>
                </Alert>
            )}
            {rows.length === 0 ? (
                <p className="rounded-xl border bg-card p-6 text-muted-foreground">
                    No machine sales or cycles in a shift of this period.
                </p>
            ) : (
                <>
                    <Totals totals={totals} />
                    <ReconciliationRows rows={rows} tz={tz} />
                </>
            )}
            {no_shift.length > 0 && <NoShiftList list={no_shift} tz={tz} />}
            <p className="text-sm text-muted-foreground">
                A cycle that starts within {grace_minutes} minutes after a shift
                closes counts in that shift. Counts only: no sale is matched to
                a particular cycle.
            </p>
        </AppLayout>
    );
}
