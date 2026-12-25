import { usePage } from '@inertiajs/react';
import CountedTogether from '@/components/CountedTogether';
import Empty from '@/components/Empty';
import Mosaic from '@/components/Mosaic';
import OfflineNotice from '@/components/OfflineNotice';
import ReconciliationFilter from '@/components/ReconciliationFilter';
import type { ReconciliationFilters } from '@/components/ReconciliationFilter';
import ReconciliationRows from '@/components/ReconciliationRows';
import SalesHeader from '@/components/SalesHeader';
import SectionHeading from '@/components/SectionHeading';
import { DayTime } from '@/components/ShopTime';
import SoldLoads from '@/components/SoldLoads';
import StatTile from '@/components/StatTile';
import StretchList from '@/components/StretchList';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import type {
    MachineRow,
    ReconciliationPeriod,
    ReconciliationTotals,
    SharedProps,
    SoldLoads as Loads,
    Stretch,
    TogetherShift,
} from '@/types';

function title(period: ReconciliationPeriod): string {
    return period.kind === 'shift' ? `${period.attendant}'s shift` : 'Machines';
}

/** What the header says under the title. */
function lines(
    period: ReconciliationPeriod,
    totals: ReconciliationTotals,
    tz: string,
) {
    if (period.kind !== 'shift') {
        return {
            now: `${totals.sold} sold · ${countedText(totals)} counted`,
            about: 'Cycles sold and counted, by machine.',
        };
    }

    const { opened_ms, closed_ms } = period;

    return {
        now: (
            <>
                Opened <DayTime ms={opened_ms} tz={tz} />
            </>
        ),
        about:
            closed_ms === null ? (
                'Still open'
            ) : (
                <>
                    Closed <DayTime ms={closed_ms} tz={tz} />
                </>
            ),
    };
}

function countedText({ at_least, counted }: ReconciliationTotals): string {
    return at_least ? `at least ${counted}` : `${counted}`;
}

function Totals({ totals }: { totals: ReconciliationTotals }) {
    const mismatched =
        totals.by_verdict.more_counted + totals.by_verdict.more_sold;

    return (
        <dl className="grid grid-cols-3 gap-3 phone:grid-cols-2">
            <StatTile label="Sold" value={totals.sold} />
            <StatTile label="Counted" value={countedText(totals)} />
            <StatTile label="Do not match" value={mismatched} />
        </dl>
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
    together,
    loads,
    shop_id,
    grace_minutes,
    filters,
    fields = {},
}: {
    period: ReconciliationPeriod;
    attendants: { id: string; username: string }[];
    rows: MachineRow[];
    shop_stretches: Stretch[];
    no_shift: MachineRow[];
    totals: ReconciliationTotals;
    open: boolean;
    together: TogetherShift[];
    loads: Loads;
    shop_id: string;
    grace_minutes: number;
    filters?: ReconciliationFilters;
    fields?: Partial<Record<'from' | 'to' | 'attendant', string>>;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const machines = rows.length > 0 ? rows : no_shift;

    return (
        <>
            <SalesHeader
                current="machines"
                title={title(period)}
                picture={
                    <Mosaic
                        of={
                            machines.length > 0
                                ? machines.map((r) => r.machine)
                                : [{ kind: 'washer' }, { kind: 'dryer' }]
                        }
                    />
                }
                {...lines(period, totals, tz)}
            />
            {filters && (
                <ReconciliationFilter
                    shopId={shop_id}
                    filters={filters}
                    fields={fields}
                    attendants={attendants}
                />
            )}
            <CountedTogether shifts={together} />
            <OfflineNotice
                {...(period.kind === 'shift'
                    ? { endMs: period.closed_ms }
                    : { lastDay: period.to })}
            />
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
            {rows.length + no_shift.length === 0 ? (
                <Empty>No machine sales or cycles in this period.</Empty>
            ) : (
                <Totals totals={totals} />
            )}
            {rows.length > 0 && (
                <ReconciliationRows label="Machines" rows={rows} tz={tz} />
            )}
            {no_shift.length > 0 && (
                <section
                    aria-labelledby="no-shift"
                    className="flex flex-col gap-3"
                >
                    <SectionHeading
                        id="no-shift"
                        note="The owner's own sales and the machines' use outside every shift."
                    >
                        With no shift open
                    </SectionHeading>
                    <ReconciliationRows
                        label="With no shift open"
                        rows={no_shift}
                        tz={tz}
                    />
                </section>
            )}
            <SoldLoads loads={loads} tz={tz} />
            <p className="text-sm text-muted-foreground">
                A cycle that starts within {grace_minutes} minutes after a shift
                closes counts in that shift. Counts only: no load is matched to
                a particular cycle.
            </p>
        </>
    );
}

ReconciliationIndex.layout = ({
    period,
}: {
    period: ReconciliationPeriod;
}) => ({
    title: title(period),
    section: 'sales',
    tint: '#7D2013',
});
