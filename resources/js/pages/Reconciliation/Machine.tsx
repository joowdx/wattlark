import { Link, usePage } from '@inertiajs/react';
import CountedTogether from '@/components/CountedTogether';
import Heading from '@/components/Heading';
import OfflineNotice from '@/components/OfflineNotice';
import { rowNotes } from '@/components/ReconciliationRows';
import SalesNav from '@/components/SalesNav';
import { ShopTime } from '@/components/ShopTime';
import StretchList from '@/components/StretchList';
import VerdictBadge from '@/components/VerdictBadge';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import { reconciliations, shiftReconciliations } from '@/lib/routes';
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

function Row({
    row,
    tz,
    label,
}: {
    row: MachineRow;
    tz: string;
    label?: string;
}) {
    const notes = rowNotes(row);

    return (
        <Card>
            <CardHeader>
                {label && (
                    <p className="text-sm text-muted-foreground">{label}</p>
                )}
                <CardTitle>
                    {row.sold} sold, {row.counted_label}
                </CardTitle>
                <CardDescription>
                    <VerdictBadge row={row} />
                </CardDescription>
            </CardHeader>
            {(notes.length > 0 || row.stretches.length > 0) && (
                <CardContent className="flex flex-col gap-1">
                    <StretchList stretches={row.stretches} tz={tz} />
                    <ul className="flex flex-col gap-0.5 text-sm text-muted-foreground">
                        {notes.map((n) => (
                            <li key={n}>{n}</li>
                        ))}
                    </ul>
                </CardContent>
            )}
        </Card>
    );
}

function Until({ ms, tz }: { ms: number | null; tz: string }) {
    return ms === null ? null : (
        <>
            {' '}
            to <ShopTime ms={ms} tz={tz} seconds={false} />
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
    sale: 'Sale',
    cycle: 'Cycle',
    stretch: 'Not seen',
    unrecognised: 'Unrecognised',
};

function at(entry: TimelineEntry): number {
    switch (entry.kind) {
        case 'sale':
            return entry.ts_ms;
        case 'stretch':
            return entry.stretch.from_ms;
        default:
            return entry.started_ms;
    }
}

function What({ entry, tz }: { entry: TimelineEntry; tz: string }) {
    switch (entry.kind) {
        case 'sale':
            return (
                <>
                    <span>
                        {entry.quantity} × {entry.item}, by {entry.attendant}
                    </span>
                    {entry.state !== 'recorded' && (
                        <Badge variant="outline">{entry.state_label}</Badge>
                    )}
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
        <Card>
            <CardHeader>
                <CardTitle>In time order</CardTitle>
                <CardDescription>
                    Sales and cycles are listed side by side. No sale is matched
                    to a particular cycle.
                </CardDescription>
            </CardHeader>
            <CardContent>
                {entries.length === 0 ? (
                    <p className="text-muted-foreground">
                        Nothing sold or counted on this machine in this period.
                    </p>
                ) : (
                    <ol className="flex flex-col">
                        {entries.map((e, i) => (
                            <li
                                key={`${e.kind}-${at(e)}-${i}`}
                                data-entry={e.kind}
                            >
                                {i > 0 && <Separator className="my-3" />}
                                <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                                    <ShopTime
                                        ms={at(e)}
                                        tz={tz}
                                        seconds={false}
                                    />
                                    <Badge variant="secondary">
                                        {kinds[e.kind]}
                                    </Badge>
                                    <What entry={e} tz={tz} />
                                    {e.no_shift && (
                                        <Badge variant="outline">
                                            No shift
                                        </Badge>
                                    )}
                                </div>
                            </li>
                        ))}
                    </ol>
                )}
            </CardContent>
        </Card>
    );
}

/**
 * One machine's sales, cycles and blind stretches on one list in time order (004 US4). Every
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
            <SalesNav
                current={period.kind === 'days' ? 'machines' : 'shifts'}
            />
            <Heading title={machine.name} description={describe(period)}>
                <Link
                    href={back(period, shop_id)}
                    className="inline-flex min-h-11 items-center text-sm underline-offset-4 hover:underline"
                >
                    Every machine
                </Link>
            </Heading>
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
            {row && <Row row={row} tz={tz} />}
            {no_shift && (
                <Row row={no_shift} tz={tz} label="With no shift open" />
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
});
