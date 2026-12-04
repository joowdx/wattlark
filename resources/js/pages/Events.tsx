import { Link, router, usePage } from '@inertiajs/react';
import { Fragment, useState } from 'react';
import Field from '@/components/Field';
import NativeSelect from '@/components/NativeSelect';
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
            <div className="border-b border-border px-4 pt-5 pb-4 md:flex md:items-end md:justify-between md:gap-8 md:px-0">
                <div className="md:max-w-sm">
                    <h1 className="text-2xl font-semibold tracking-[-0.01em]">
                        Events
                    </h1>
                    <p className="mt-1 mb-3.5 text-muted-foreground">
                        Every gap and plug event, with its cause. Times in{' '}
                        {time_zone}.
                    </p>
                </div>
                <FilterForm
                    shopId={shopId}
                    filters={filters}
                    fields={fields}
                    machines={machines}
                />
            </div>

            {newest && (
                <p className="px-4 pt-3 md:px-0">
                    <Link
                        href={EventsController.url(shopId, {
                            query: query(filters),
                        })}
                        className="font-semibold underline underline-offset-4"
                    >
                        Newest events
                    </Link>
                </p>
            )}

            {events.length === 0 ? (
                !refused && (
                    <p className="px-4 py-6 text-muted-foreground md:px-0">
                        No events match.
                    </p>
                )
            ) : (
                <EventList events={events} tz={tz} now={now} />
            )}

            {older_before_id !== null && (
                <div className="flex items-center justify-between gap-3 px-4 py-3.5 md:px-0">
                    <span className="text-[13px] text-muted-foreground">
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
            className="grid grid-cols-2 items-start gap-2.5 md:flex md:flex-wrap md:items-end"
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
                    className="inline-flex min-h-11 items-center px-2 underline underline-offset-4"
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
            <div className="md:hidden">
                {days.map((d) => (
                    <Fragment key={d.label}>
                        <h2 className="px-4 pt-4 pb-1.5 text-[13px] font-semibold text-muted-foreground">
                            {d.label}
                        </h2>
                        <ul>
                            {d.events.map((e) => (
                                <li
                                    key={e.id}
                                    data-event={e.id}
                                    className={cn(
                                        'px-4 py-3',
                                        e.ended_ms === null
                                            ? 'bg-foreground text-background'
                                            : 'border-b border-border',
                                    )}
                                >
                                    <div className="flex justify-between gap-3">
                                        <strong className="font-semibold">
                                            {kindText(labels, e.kind)} ·{' '}
                                            {e.place}
                                        </strong>
                                        <span className="whitespace-nowrap tabular-nums">
                                            {span(e, tz)}
                                        </span>
                                    </div>
                                    {e.cause && (
                                        <p className="mt-0.5">
                                            {causeText(labels, e.cause)}
                                        </p>
                                    )}
                                    <div
                                        className={cn(
                                            'text-[13px]',
                                            e.ended_ms === null
                                                ? 'text-background/80'
                                                : 'text-muted-foreground',
                                        )}
                                    >
                                        {[
                                            e.detail,
                                            length(e, now),
                                            e.ended_ms === null &&
                                                'Still open.',
                                        ]
                                            .filter(Boolean)
                                            .join('. ')}
                                    </div>
                                </li>
                            ))}
                        </ul>
                    </Fragment>
                ))}
            </div>

            <table className="hidden w-full border-collapse text-left md:table">
                <thead>
                    <tr className="border-b border-foreground text-[13px] text-muted-foreground">
                        <th scope="col" className="py-2.5 pr-4 font-semibold">
                            When
                        </th>
                        <th scope="col" className="py-2.5 pr-4 font-semibold">
                            Machine
                        </th>
                        <th scope="col" className="py-2.5 pr-4 font-semibold">
                            Event
                        </th>
                        <th scope="col" className="py-2.5 pr-4 font-semibold">
                            Cause and detail
                        </th>
                        <th
                            scope="col"
                            className="py-2.5 text-right font-semibold"
                        >
                            Length
                        </th>
                    </tr>
                </thead>
                <tbody>
                    {events.map((e) => (
                        <tr
                            key={e.id}
                            id={`event-${e.id}`}
                            data-event={e.id}
                            className={cn(
                                'border-b border-border align-top',
                                e.ended_ms === null &&
                                    'bg-foreground text-background',
                            )}
                        >
                            <td className="py-3 pr-4">
                                <span title={fmtInZone(e.started_ms, tz)}>
                                    {
                                        dayLabel(e.started_ms, tz, now).split(
                                            ',',
                                        )[0]
                                    }
                                </span>
                                <br />
                                <span className="text-[13px] whitespace-nowrap tabular-nums">
                                    {span(e, tz)}
                                </span>
                            </td>
                            <td className="py-3 pr-4">{e.place}</td>
                            <td className="py-3 pr-4">
                                {kindText(labels, e.kind)}
                            </td>
                            <td className="py-3 pr-4">
                                {e.cause && causeText(labels, e.cause)}
                                {e.cause && e.detail && <br />}
                                <span
                                    className={cn(
                                        'text-[13px]',
                                        e.ended_ms === null
                                            ? 'text-background/80'
                                            : 'text-muted-foreground',
                                    )}
                                >
                                    {e.detail}
                                    {e.ended_ms === null && ' Still open.'}
                                </span>
                            </td>
                            <td className="py-3 text-right whitespace-nowrap tabular-nums">
                                {length(e, now) ?? '—'}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </>
    );
}
