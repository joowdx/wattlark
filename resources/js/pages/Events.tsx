import { Link, router, usePage } from '@inertiajs/react';
import { PlugIcon, StoreIcon, WashingMachineIcon } from 'lucide-react';
import { useState } from 'react';
import CauseText from '@/components/CauseText';
import Choice from '@/components/Choice';
import DataTable from '@/components/DataTable';
import DateField from '@/components/DateField';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import FiltersForm from '@/components/Filters';
import Named from '@/components/Named';
import PageHeader from '@/components/PageHeader';
import Picture from '@/components/Picture';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useNow } from '@/hooks/useNow';
import { useLabels } from '@/lib/labels';
import {
    durationText,
    fmtInZone,
    localDate,
    localMidnightMs,
    timeOfDay,
    zone,
} from '@/lib/time';
import { cn } from '@/lib/utils';
import { shopEvents } from '@/lib/routes';
import type { SharedProps } from '@/types';

type Event = {
    id: string;
    kind: string;
    /** The kind in words, by the gap cause's side (spec 009). */
    word: string;
    cause: string | null;
    machine_id: string | null;
    device_id: string | null;
    place: string;
    started_ms: number;
    ended_ms: number | null;
    detail: string;
};

type Filters = Record<'machine_id' | 'kind' | 'cause' | 'from' | 'to', string>;

type Props = {
    events: Event[];
    filters: Filters;
    fields: Partial<Record<keyof Filters, string>>;
    machines: { id: string; name: string }[];
    older_before_id: number | null;
    newest: boolean;
    time_zone: string;
    server_now_ms: number;
};

/** The filters that are set, for the address (an empty one is left out). */
function query(f: Partial<Filters>): Record<string, string> {
    return Object.fromEntries(
        Object.entries(f).filter(([, v]) => v !== undefined && v !== ''),
    ) as Record<string, string>;
}

function eventsUrl(shopId: string, q: Record<string, string> = {}): string {
    const search = new URLSearchParams(q).toString();

    return shopEvents.index.url(shopId) + (search ? `?${search}` : '');
}

/**
 * The shop's events, newest first, each with its local day (005 AS4-1 to AS4-3). The filters are a
 * `GET` form, so the address keeps the view; "Older events" carries `before_id`.
 */
export default function Events({
    events,
    filters,
    fields,
    machines,
    older_before_id,
    newest,
    time_zone,
    server_now_ms,
}: Props) {
    const shopId = usePage<SharedProps>().props.currentShop!.id;
    const tz = zone(time_zone);
    const now = useNow(server_now_ms);
    const refused = Object.keys(fields).length > 0;

    return (
        <>
            <PageHeader label="Events" title="What went wrong, and when">
                Every gap and plug event, with its cause. Times in {time_zone}.
            </PageHeader>
            <FilterForm
                key={JSON.stringify(filters)}
                shopId={shopId}
                filters={filters}
                fields={fields}
                machines={machines}
            />

            {newest && (
                <Link
                    href={eventsUrl(shopId, query(filters))}
                    className="inline-flex min-h-11 items-center self-start font-semibold underline underline-offset-4"
                >
                    Newest events
                </Link>
            )}

            {events.length === 0 ? (
                !refused && <Empty>No events match.</Empty>
            ) : (
                <EventTable events={events} tz={tz} now={now} />
            )}

            {older_before_id !== null && (
                <div className="flex items-center justify-between gap-3">
                    <span className="text-sm text-muted-foreground">
                        {events.length} events on this page
                    </span>
                    <Button variant="outline" asChild>
                        <Link
                            href={eventsUrl(shopId, {
                                ...query(filters),
                                before_id: String(older_before_id),
                            })}
                            preserveScroll={false}
                        >
                            Older events
                        </Link>
                    </Button>
                </div>
            )}
        </>
    );
}

Events.layout = { title: 'Events', section: 'events', tint: '#7D2013' };

function FilterForm({
    shopId,
    filters,
    fields,
    machines,
}: {
    shopId: string;
    filters: Filters;
    fields: Props['fields'];
    machines: Props['machines'];
}) {
    const labels = useLabels();
    const [days, setDays] = useState({ from: filters.from, to: filters.to });
    const [processing, setProcessing] = useState(false);
    const action = shopEvents.index.url(shopId);

    return (
        // A GET form: without script the browser sends it as is; with script the empty
        // filters are left out of the address.
        <FiltersForm
            action={action}
            method="get"
            onSubmit={(e) => {
                e.preventDefault();
                const data = Object.fromEntries(
                    new FormData(e.currentTarget),
                ) as Partial<Filters>;
                router.get(action, query(data), {
                    onStart: () => setProcessing(true),
                    onFinish: () => setProcessing(false),
                });
            }}
        >
            <Field
                id="filter-machine"
                label="Machine"
                className="min-[821px]:w-44"
            >
                <Choice
                    id="filter-machine"
                    name="machine_id"
                    defaultValue={filters.machine_id}
                    options={[
                        { value: '', label: 'All machines' },
                        ...machines.map((m) => ({
                            value: m.id,
                            label: m.name,
                        })),
                    ]}
                />
            </Field>
            <Field id="filter-kind" label="Kind" className="min-[821px]:w-44">
                <Choice
                    id="filter-kind"
                    name="kind"
                    defaultValue={filters.kind}
                    options={[
                        { value: '', label: 'All kinds' },
                        ...Object.entries(labels.kinds).map(([k, text]) => ({
                            value: k,
                            label: text,
                        })),
                    ]}
                />
            </Field>
            <Field
                id="filter-cause"
                label="Cause"
                className="col-span-2 min-[821px]:w-64"
            >
                <Choice
                    id="filter-cause"
                    name="cause"
                    defaultValue={filters.cause}
                    options={[
                        { value: '', label: 'All causes' },
                        ...Object.entries(labels.causes).map(([c, text]) => ({
                            value: c,
                            label: text,
                        })),
                    ]}
                />
            </Field>
            <DateField
                id="filter-from"
                name="from"
                label="From"
                value={days.from}
                onChange={(from) => setDays({ ...days, from })}
                error={fields.from}
            />
            <DateField
                id="filter-to"
                name="to"
                label="To"
                value={days.to}
                onChange={(to) => setDays({ ...days, to })}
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
                    href={shopEvents.index.url(shopId)}
                    className="inline-flex min-h-11 items-center px-2 underline underline-offset-4"
                >
                    Clear
                </Link>
            </div>
        </FiltersForm>
    );
}

/** `Today, Thursday 4 December`, in the zone. */
function dayLabel(ms: number, tz: string, now: number): string {
    const day = localDate(ms, tz);
    const today = localDate(now, tz);
    const yesterday =
        today === null ? null : localDate(localMidnightMs(today, tz) - 1, tz);
    const words = new Intl.DateTimeFormat('en-GB', {
        timeZone: tz,
        weekday: 'long',
        day: 'numeric',
        month: 'long',
    }).format(ms);

    if (day === today) {
        return `Today, ${words}`;
    }

    return day === yesterday ? `Yesterday, ${words}` : words;
}

/** How long it took, or has taken so far; an instant event has no length. */
function Lasted({ e, tz, now }: { e: Event; tz: string; now: number }) {
    if (e.ended_ms === null) {
        return <>{durationText(now - e.started_ms)} so far</>;
    }

    if (e.ended_ms === e.started_ms) {
        return <>—</>;
    }

    return (
        <>
            {durationText(e.ended_ms - e.started_ms)}
            <div className="text-sm text-muted-foreground">
                until {timeOfDay(e.ended_ms, tz)}
            </div>
        </>
    );
}

function EventTable({
    events,
    tz,
    now,
}: {
    events: Event[];
    tz: string;
    now: number;
}) {
    return (
        <DataTable
            label="Events"
            rows={events}
            rowKey={(e) => e.id}
            rowProps={eventMarks}
            columns={[
                {
                    key: 'machine',
                    label: 'Machine',
                    cell: (e) => (
                        <Named picture={<PlacePicture event={e} />}>
                            {e.place}
                        </Named>
                    ),
                },
                {
                    key: 'what',
                    label: 'What happened',
                    cell: (e) => <What e={e} />,
                },
                {
                    key: 'started',
                    label: 'Started',
                    cell: (e) => (
                        <div
                            title={fmtInZone(e.started_ms, tz)}
                            className="tabular-nums"
                        >
                            {timeOfDay(e.started_ms, tz)}
                            <div className="text-sm text-muted-foreground">
                                {dayLabel(e.started_ms, tz, now)}
                            </div>
                        </div>
                    ),
                },
                {
                    key: 'lasted',
                    label: 'Lasted',
                    align: 'end',
                    cell: (e) => (
                        <div className="tabular-nums">
                            <Lasted e={e} tz={tz} now={now} />
                        </div>
                    ),
                },
            ]}
        />
    );
}

function eventMarks(e: Event) {
    return { id: `event-${e.id}`, 'data-event': e.id };
}

/** What it was, in the warning colour while it lasts, with its cause and detail. */
function What({ e }: { e: Event }) {
    const ongoing = e.ended_ms === null;

    return (
        <>
            <div className="flex flex-wrap items-center gap-2">
                <span
                    className={cn(
                        'font-semibold',
                        ongoing && 'text-destructive',
                    )}
                >
                    {e.word}
                </span>
                {ongoing && <Badge variant="destructive">Ongoing</Badge>}
            </div>
            {e.cause && <CauseText code={e.cause} className="block text-sm" />}
            {e.detail && (
                <div className="text-sm wrap-anywhere text-muted-foreground">
                    {e.detail}
                </div>
            )}
        </>
    );
}

/**
 * The machine's picture. The frame knows the kind of the machines in use only, so one taken out
 * of use, a plug and the whole shop get a sign instead.
 */
function PlacePicture({ event }: { event: Event }) {
    const { frame } = usePage<SharedProps>().props;
    const machine = frame?.machines.find((m) => m.id === event.machine_id);

    if (machine) {
        return <Picture kind={machine.kind} size={42} />;
    }

    const Sign = event.machine_id
        ? WashingMachineIcon
        : event.device_id
          ? PlugIcon
          : StoreIcon;

    return (
        <span
            aria-hidden="true"
            className="grid size-10.5 shrink-0 place-items-center rounded-md bg-[#333]"
        >
            <Sign className="size-5" />
        </span>
    );
}
