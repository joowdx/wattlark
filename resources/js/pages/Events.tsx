import { Link, router, usePage } from '@inertiajs/react';
import { Fragment, useState } from 'react';
import Field from '@/components/Field';
import Heading from '@/components/Heading';
import NativeSelect from '@/components/NativeSelect';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useNow } from '@/hooks/useNow';
import AppLayout from '@/layouts/AppLayout';
import { causeText, kindText, useLabels } from '@/lib/labels';
import {
    durationText,
    fmtInZone,
    localDate,
    localMidnightMs,
    timeOfDay,
    zone,
} from '@/lib/time';
import { cn } from '@/lib/utils';
import EventsController from '@/actions/App/Http/Controllers/Web/EventsController';
import type { SharedProps } from '@/types';

type Event = {
    id: number;
    kind: string;
    cause: string | null;
    machine_id: number | null;
    device_id: number | null;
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
    machines: { id: number; name: string }[];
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

/**
 * The shop's events, newest first, grouped by local day (005 AS4-1 to AS4-3). The filters are a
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
        <AppLayout title="Events" section="events">
            <div className="space-y-4">
                <Heading
                    title="Events"
                    description={`Every gap and plug event, with its cause. Times in ${time_zone}.`}
                />
                <FilterForm
                    shopId={shopId}
                    filters={filters}
                    fields={fields}
                    machines={machines}
                />
            </div>

            {newest && (
                <p className="text-sm">
                    <Link
                        href={EventsController.url(shopId, {
                            query: query(filters),
                        })}
                        className="font-medium underline underline-offset-4"
                    >
                        Newest events
                    </Link>
                </p>
            )}

            {events.length === 0 ? (
                !refused && (
                    <p className="rounded-xl border border-dashed p-6 text-sm text-muted-foreground">
                        No events match.
                    </p>
                )
            ) : (
                <EventList events={events} tz={tz} now={now} />
            )}

            {older_before_id !== null && (
                <div className="flex items-center justify-between gap-3">
                    <span className="text-sm text-muted-foreground">
                        {events.length} events on this page
                    </span>
                    <Button variant="outline" asChild>
                        <Link
                            href={EventsController.url(shopId, {
                                query: {
                                    ...query(filters),
                                    before_id: String(older_before_id),
                                },
                            })}
                            preserveScroll={false}
                        >
                            Older events
                        </Link>
                    </Button>
                </div>
            )}
        </AppLayout>
    );
}

function FilterForm({
    shopId,
    filters,
    fields,
    machines,
}: {
    shopId: number;
    filters: Filters;
    fields: Props['fields'];
    machines: Props['machines'];
}) {
    const labels = useLabels();
    const [processing, setProcessing] = useState(false);
    const action = EventsController.url(shopId);

    return (
        // A GET form: without script the browser sends it as is; with script the empty
        // filters are left out of the address.
        <form
            key={JSON.stringify(filters)}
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
            className="grid grid-cols-2 items-start gap-3 rounded-xl border bg-card p-4 shadow-xs md:flex md:flex-wrap md:items-end"
        >
            <Field id="filter-machine" label="Machine">
                <NativeSelect
                    id="filter-machine"
                    name="machine_id"
                    defaultValue={filters.machine_id}
                >
                    <option value="">All machines</option>
                    {machines.map((m) => (
                        <option key={m.id} value={m.id}>
                            {m.name}
                        </option>
                    ))}
                </NativeSelect>
            </Field>
            <Field id="filter-kind" label="Kind">
                <NativeSelect
                    id="filter-kind"
                    name="kind"
                    defaultValue={filters.kind}
                >
                    <option value="">All kinds</option>
                    {Object.entries(labels.kinds).map(([k, text]) => (
                        <option key={k} value={k}>
                            {text}
                        </option>
                    ))}
                </NativeSelect>
            </Field>
            <Field id="filter-cause" label="Cause" className="col-span-2">
                <NativeSelect
                    id="filter-cause"
                    name="cause"
                    defaultValue={filters.cause}
                >
                    <option value="">All causes</option>
                    {Object.entries(labels.causes).map(([c, text]) => (
                        <option key={c} value={c}>
                            {text}
                        </option>
                    ))}
                </NativeSelect>
            </Field>
            <Field
                id="filter-from"
                name="from"
                type="date"
                label="From"
                defaultValue={filters.from}
                error={fields.from}
            />
            <Field
                id="filter-to"
                name="to"
                type="date"
                label="To"
                defaultValue={filters.to}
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
                    href={EventsController.url(shopId)}
                    className="inline-flex min-h-9 items-center px-2 text-sm underline underline-offset-4"
                >
                    Clear
                </Link>
            </div>
        </form>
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

/** `14:02:11 – now`, `11:45:27 – 11:46:05`, or one time for an instant event. */
function span(e: Event, tz: string): string {
    const start = timeOfDay(e.started_ms, tz);

    if (e.ended_ms === null) {
        return `${start} – now`;
    }

    return e.ended_ms === e.started_ms
        ? start
        : `${start} – ${timeOfDay(e.ended_ms, tz)}`;
}

function length(e: Event, now: number): string | null {
    if (e.ended_ms === e.started_ms) {
        return null;
    }

    return durationText((e.ended_ms ?? now) - e.started_ms);
}

/** One list grouped by day on a phone, a table on a wide screen (the mock-ups). */
function EventList({
    events,
    tz,
    now,
}: {
    events: Event[];
    tz: string;
    now: number;
}) {
    const labels = useLabels();
    const days: { label: string; events: Event[] }[] = [];

    for (const e of events) {
        const label = dayLabel(e.started_ms, tz, now);
        const last = days.at(-1);

        if (last?.label === label) {
            last.events.push(e);
        } else {
            days.push({ label, events: [e] });
        }
    }

    return (
        <>
            <div className="space-y-4 md:hidden">
                {days.map((d) => (
                    <Fragment key={d.label}>
                        <section className="space-y-2">
                            <h2 className="text-sm font-medium text-muted-foreground">
                                {d.label}
                            </h2>
                            <ul className="divide-y overflow-hidden rounded-xl border bg-card shadow-xs">
                                {d.events.map((e) => (
                                    <li
                                        key={e.id}
                                        data-event={e.id}
                                        className={cn(
                                            'space-y-1 px-4 py-3 text-sm',
                                            e.ended_ms === null &&
                                                'border-l-2 border-l-destructive',
                                        )}
                                    >
                                        <div className="flex justify-between gap-3">
                                            <strong className="font-medium">
                                                {kindText(labels, e.kind)} ·{' '}
                                                {e.place}
                                            </strong>
                                            <span className="whitespace-nowrap text-muted-foreground tabular-nums">
                                                {span(e, tz)}
                                            </span>
                                        </div>
                                        {e.cause && (
                                            <p>{causeText(labels, e.cause)}</p>
                                        )}
                                        {e.ended_ms === null && (
                                            <Badge variant="destructive">
                                                Ongoing
                                            </Badge>
                                        )}
                                        <div className="text-muted-foreground">
                                            {[e.detail, length(e, now)]
                                                .filter(Boolean)
                                                .join('. ')}
                                        </div>
                                    </li>
                                ))}
                            </ul>
                        </section>
                    </Fragment>
                ))}
            </div>

            <div className="hidden overflow-hidden rounded-xl border bg-card shadow-xs md:block">
                <table className="w-full caption-bottom text-left text-sm">
                    <thead className="[&_tr]:border-b">
                        <tr className="text-muted-foreground">
                            <th scope="col" className="h-10 px-4 font-medium">
                                When
                            </th>
                            <th scope="col" className="h-10 px-4 font-medium">
                                Machine
                            </th>
                            <th scope="col" className="h-10 px-4 font-medium">
                                Event
                            </th>
                            <th scope="col" className="h-10 px-4 font-medium">
                                Cause and detail
                            </th>
                            <th
                                scope="col"
                                className="h-10 px-4 text-right font-medium"
                            >
                                Length
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&_tr:last-child]:border-0">
                        {events.map((e) => (
                            <tr
                                key={e.id}
                                id={`event-${e.id}`}
                                data-event={e.id}
                                className={cn(
                                    'border-b align-top transition-colors hover:bg-muted/50',
                                    e.ended_ms === null &&
                                        'bg-destructive/5 dark:bg-destructive/10',
                                )}
                            >
                                <td className="p-4">
                                    <span title={fmtInZone(e.started_ms, tz)}>
                                        {
                                            dayLabel(
                                                e.started_ms,
                                                tz,
                                                now,
                                            ).split(',')[0]
                                        }
                                    </span>
                                    <br />
                                    <span className="whitespace-nowrap text-muted-foreground tabular-nums">
                                        {span(e, tz)}
                                    </span>
                                </td>
                                <td className="p-4 font-medium">{e.place}</td>
                                <td className="p-4">
                                    {kindText(labels, e.kind)}
                                    {e.ended_ms === null && (
                                        <Badge
                                            variant="destructive"
                                            className="ml-2"
                                        >
                                            Ongoing
                                        </Badge>
                                    )}
                                </td>
                                <td className="p-4">
                                    {e.cause && causeText(labels, e.cause)}
                                    {e.cause && e.detail && <br />}
                                    <span className="text-muted-foreground">
                                        {e.detail}
                                    </span>
                                </td>
                                <td className="p-4 text-right whitespace-nowrap tabular-nums">
                                    {length(e, now) ?? '—'}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </>
    );
}
