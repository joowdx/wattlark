import { Link, usePage } from '@inertiajs/react';
import CountedTogether from '@/components/CountedTogether';
import Empty from '@/components/Empty';
import OfflineNotice from '@/components/OfflineNotice';
import PageHeader from '@/components/PageHeader';
import Picture from '@/components/Picture';
import { NotPaidYet, notesOf } from '@/components/ReconciliationRows';
import SalesTabs from '@/components/SalesTabs';
import SectionHeading from '@/components/SectionHeading';
import { DayTime } from '@/components/ShopTime';
import StretchList from '@/components/StretchList';
import VerdictBadge from '@/components/VerdictBadge';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { PANEL } from '@/lib/look';
import { reconciliations, shiftReconciliations } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type {
    MachineRow,
    ReconciliationPeriod,
    SharedProps,
    Stretch,
    TogetherShift,
    TimelineEntry,
} from '@/types';

/** The page of every machine for the same period. */
function back(period: ReconciliationPeriod, shopId: string): string {
    if (period.kind === 'shift') {
        return shiftReconciliations.show.url(period.shift_id);
    }

    const query = new URLSearchParams();

    if (period.from) {
        query.set('from', period.from);
    }

    if (period.to) {
        query.set('to', period.to);
    }

    const text = query.toString();

    return `${reconciliations.index.url(shopId)}${text ? `?${text}` : ''}`;
}

function describe(period: ReconciliationPeriod): string {
    if (period.kind === 'shift') {
        return `${period.attendant}'s shift`;
    }

    return period.from === period.to
        ? `${period.from ?? 'Every day'}`
        : `${period.from ?? 'the start'} to ${period.to ?? 'today'}`;
}

/** What was sold against what was counted, and the verdict. */
function Compared({ row, tz }: { row: MachineRow; tz: string }) {
    return (
        <div className={cn(PANEL, 'flex flex-col gap-2')}>
            <p className="text-[1.75rem] leading-tight font-bold tracking-[-.04em]">
                {row.sold} sold, {row.counted_label}
            </p>
            <NotPaidYet row={row} />
            <VerdictBadge row={row} />
            {notesOf(row, tz)}
        </div>
    );
}

function Until({ ms, tz }: { ms: number | null; tz: string }) {
    return ms === null ? null : (
        <>
            {' '}
            to <DayTime ms={ms} tz={tz} />
        </>
    );
}

function StretchEntry({ stretch, tz }: { stretch: Stretch; tz: string }) {
    return (
        <>
            {stretch.cause_label}
            {stretch.open ? (
                ' to now, still going'
            ) : (
                <Until ms={stretch.to_ms} tz={tz} />
            )}
        </>
    );
}

const kinds: Record<TimelineEntry['kind'], string> = {
    put_in: 'Order',
    cycle: 'Cycle',
    stretch: 'Not seen',
    unrecognised: 'Unrecognised',
};

function at(entry: TimelineEntry): number {
    switch (entry.kind) {
        case 'put_in':
            return entry.ts_ms;
        case 'stretch':
            return entry.stretch.from_ms;
        default:
            return entry.started_ms;
    }
}

function What({ entry, tz }: { entry: TimelineEntry; tz: string }) {
    switch (entry.kind) {
        case 'put_in':
            return (
                <>
                    <span>
                        Put in: {entry.number}, {entry.item}, by{' '}
                        {entry.attendant}
                    </span>
                    {entry.state !== 'recorded' && (
                        <Badge variant="outline">{entry.state_label}</Badge>
                    )}
                    {entry.owed && <Badge variant="outline">Not paid</Badge>}
                </>
            );
        case 'cycle':
            return (
                <>
                    <span>
                        {entry.status === 'in_progress' ? (
                            'Running'
                        ) : (
                            <>
                                Ran
                                <Until ms={entry.ended_ms} tz={tz} />
                            </>
                        )}
                    </span>
                    {entry.flags_label && (
                        <span className="text-sm text-muted-foreground">
                            {entry.flags_label}
                        </span>
                    )}
                </>
            );
        case 'stretch':
            return (
                <span>
                    <StretchEntry stretch={entry.stretch} tz={tz} />
                </span>
            );
        case 'unrecognised':
            return (
                <span>
                    Unrecognised use, not counted
                    <Until ms={entry.ended_ms} tz={tz} />
                </span>
            );
    }
}

function Entries({ entries, tz }: { entries: TimelineEntry[]; tz: string }) {
    return (
        <section aria-labelledby="time-order" className="flex flex-col gap-4">
            <SectionHeading
                id="time-order"
                note="Loads put in and cycles are listed side by side. No load is matched to a particular cycle."
            >
                In time order
            </SectionHeading>
            {entries.length === 0 ? (
                <Empty>
                    Nothing sold or counted on this machine in this period.
                </Empty>
            ) : (
                <ol className={cn(PANEL, 'flex flex-col divide-y py-1.5')}>
                    {entries.map((e, i) => (
                        <li
                            key={`${e.kind}-${at(e)}-${i}`}
                            data-entry={e.kind}
                            className="flex flex-wrap items-center gap-x-3 gap-y-1 py-3"
                        >
                            <DayTime
                                ms={at(e)}
                                tz={tz}
                                className="min-w-32 text-muted-foreground"
                            />
                            <Badge variant="secondary">{kinds[e.kind]}</Badge>
                            <What entry={e} tz={tz} />
                            {e.no_shift && (
                                <Badge variant="outline">No shift</Badge>
                            )}
                        </li>
                    ))}
                </ol>
            )}
        </section>
    );
}

/**
 * One machine's loads, cycles and blind stretches on one list in time order (004 US4). Every
 * word about the verdict comes from the server.
 */
export default function ReconciliationMachine({
    period,
    machine,
    row,
    no_shift,
    shop_stretches,
    entries,
    open,
    together,
    shop_id,
    fields = {},
}: {
    period: ReconciliationPeriod;
    machine: MachineRow['machine'];
    row: MachineRow | null;
    no_shift: MachineRow | null;
    shop_stretches: Stretch[];
    entries: TimelineEntry[];
    open: boolean;
    together: TogetherShift[];
    shop_id: string;
    grace_minutes: number;
    fields?: Partial<Record<'shift' | 'from' | 'to', string>>;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const refused = Object.values(fields);

    return (
        <>
            <PageHeader
                label="Sales"
                title={machine.name}
                picture={<Picture kind={machine.kind} />}
            >
                {describe(period)}
            </PageHeader>
            <SalesTabs current="machines" />
            <Link
                href={back(period, shop_id)}
                className="inline-flex min-h-11 items-center self-start underline underline-offset-4"
            >
                Every machine
            </Link>
            {refused.length > 0 && (
                <Alert variant="destructive">
                    <AlertTitle>This period cannot be shown</AlertTitle>
                    <AlertDescription>
                        <ul>
                            {refused.map((r) => (
                                <li key={r}>{r}</li>
                            ))}
                        </ul>
                    </AlertDescription>
                </Alert>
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
            {row && <Compared row={row} tz={tz} />}
            {no_shift && (
                <section
                    aria-labelledby="no-shift"
                    className="flex flex-col gap-4"
                >
                    <SectionHeading id="no-shift">
                        With no shift open
                    </SectionHeading>
                    <Compared row={no_shift} tz={tz} />
                </section>
            )}
            {shop_stretches.length > 0 && (
                <Alert>
                    <AlertTitle>No plug could be read for a while</AlertTitle>
                    <AlertDescription>
                        <StretchList stretches={shop_stretches} tz={tz} />
                    </AlertDescription>
                </Alert>
            )}
            {refused.length === 0 && <Entries entries={entries} tz={tz} />}
        </>
    );
}

ReconciliationMachine.layout = ({
    machine,
}: {
    machine: MachineRow['machine'];
}) => ({
    title: machine.name,
    section: 'sales',
    tint: '#7D2013',
});
