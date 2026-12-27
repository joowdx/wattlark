import type {
    LoadNow,
    OrderRow,
    Queue,
    QueuePart,
    ReleaseNow,
    RunRow,
    SoldItem,
    Thing,
    ThingNow,
} from '@/types';

/** What the server says of a file for a photo. */
export const PHOTO_LIMIT = {
    bytes: 1_000,
    message: 'That photo is too large.',
};

/** Something sold with an order, that the queue does not follow by itself. */
export const bought = (
    kind: SoldItem['kind'],
    name: string,
    more: Partial<SoldItem> = {},
): SoldItem => ({
    line: 1,
    part: null,
    item_id: name,
    kind,
    name,
    quantity: 1,
    package: null,
    tracked: false,
    queue_id: null,
    asks_photo: 'no',
    open_pieces: [],
    icon: null,
    colour: null,
    photos: [],
    no_photo: null,
    add_ons: [],
    ...more,
});

/** A queue with these steps; the first is where its things start. */
export const queueOf = (
    id: string,
    name: string,
    steps: string[],
    more: Partial<Queue> = {},
): Queue => ({
    id,
    name,
    place: 0,
    original: false,
    has_services: true,
    removed_ms: null,
    steps: steps.map((step, place) => ({
        id: `${id}-${place}`,
        name: step,
        place,
        created_ms: 0,
        removed_ms: null,
        before_id: null,
    })),
    ...more,
});

/** The queue that every shop has at first. */
export const SERVICES = queueOf('services', 'Services', [
    'To do',
    'In progress',
]);

/** A single item of an order in a queue. */
export const thingNow = (
    step: string,
    thing: Thing = { line: 1, piece: 1 },
    more: Partial<ThingNow> = {},
): ThingNow => ({
    thing,
    step,
    since_ms: 0,
    by: null,
    step_name: '',
    undoes_next: null,
    released: null,
    ...more,
});

/** What an order has in a queue: `step` is the lowest of what is still in the shop. */
export function partOf({ id, steps }: Queue, things: ThingNow[]): QueuePart {
    const order = [...steps.map((s) => s.id), 'ready'];
    const left = things
        .filter((t) => t.released === null)
        .toSorted((a, b) => order.indexOf(a.step) - order.indexOf(b.step));

    return {
        queue_id: id,
        step: left[0]?.step ?? 'released',
        since_ms: left[0]?.since_ms ?? 0,
        things,
    };
}

export const releaseNow = (
    id: string,
    things: Thing[],
    more: Partial<ReleaseNow> = {},
): ReleaseNow => ({
    id,
    ms: 0,
    by: 'liza',
    device: null,
    early: false,
    reason: null,
    things,
    ...more,
});

/** The loads that the runs of an order go as. */
export function loadsNow(
    runs: RunRow[],
    released: string | null = null,
): LoadNow[] {
    const washes = runs.filter((r) => r.kind === 'washer');
    const dries = runs.filter((r) => r.kind === 'dryer');
    const loads = Math.min(washes.length, dries.length) || runs.length;

    return Array.from({ length: loads }, (_, i) => ({
        no: i + 1,
        released,
        things: runs
            .filter(
                ({ kind, no }) =>
                    Math.min(
                        (kind === 'washer' ? washes : dries).findIndex(
                            (r) => r.no === no,
                        ),
                        loads - 1,
                    ) === i,
            )
            .map(({ kind, no }) => ({ run: kind, no })),
    }));
}

/** An order of washes and dries alone, whose laundry is where the whole order is. */
export type LaundryRow = Omit<OrderRow, 'laundry' | 'queues' | 'releases'> & {
    undoes_next: string | null;
};

export function laundryOnly({ undoes_next, ...row }: LaundryRow): OrderRow {
    const release = row.released && (undoes_next ?? 'release');
    const loads = loadsNow(row.runs, release);

    return {
        ...row,
        laundry: {
            stage: row.stage,
            since_ms: row.since_ms,
            undoes_next: release ? null : undoes_next,
            loads,
        },
        queues: [],
        releases:
            row.released && release
                ? [
                      {
                          ...row.released,
                          id: release,
                          things: loads.flatMap((l) => l.things),
                      },
                  ]
                : [],
    };
}

/** The first of an order's services in this stage of SERVICES, and nothing else of it. */
export const servicesAt = (
    stage: OrderRow['stage'],
    since_ms: number,
    more: Partial<ThingNow> = {},
    line = 1,
): QueuePart =>
    partOf(SERVICES, [
        thingNow(
            { to_do: 'services-0', in_progress: 'services-1' }[
                stage as string
            ] ?? 'ready',
            { line, piece: 1 },
            { since_ms, step_name: stage, ...more },
        ),
    ]);

const isSame = (a: Thing, b: Thing) => JSON.stringify(a) === JSON.stringify(b);

/** The order after a release of these things of it, or of all that is left. */
export function afterRelease(
    order: OrderRow,
    { things: gone, ...more }: Partial<ReleaseNow> = {},
): OrderRow {
    const id = more.id ?? 'release';
    const goes = (thing: Thing) =>
        !gone || gone.some((other) => isSame(other, thing));
    const loads = (order.laundry?.loads ?? []).map((load) =>
        load.released === null && load.things.every(goes)
            ? { ...load, released: id }
            : load,
    );
    const queues = order.queues.map(({ things, ...part }) => {
        const after = things.map((t) =>
            t.released === null && goes(t.thing) ? { ...t, released: id } : t,
        );

        return {
            ...part,
            things: after,
            step: after.every((t) => t.released) ? 'released' : part.step,
        };
    });
    const went = [
        ...loads.flatMap((l) => (l.released === id ? l.things : [])),
        ...queues.flatMap(({ things }) =>
            things.flatMap((t) => (t.released === id ? [t.thing] : [])),
        ),
    ];
    const release = releaseNow(id, went, more);
    const laundryOut = loads.every((l) => l.released);
    const all = laundryOut && queues.every((q) => q.step === 'released');

    return {
        ...order,
        ...(all && { stage: 'released', released: release }),
        laundry: order.laundry && {
            ...order.laundry,
            loads,
            stage: laundryOut ? 'released' : order.laundry.stage,
        },
        queues,
        releases: [release, ...order.releases],
    };
}

export const SHOES = queueOf('q1', 'Shoes', ['To do', 'Cleaning', 'Drying'], {
    place: 1,
});

/** An order of pairs of shoes alone, each in the step given. */
export const pairsOf = (
    number: number,
    steps: string[],
    since_ms: number,
    more: Partial<OrderRow> = {},
): OrderRow => ({
    id: `o${number}`,
    number,
    name: null,
    stage: 'to_do',
    since_ms,
    sold_ms: since_ms,
    last_entry: 'e1',
    laundry: null,
    queues: [
        partOf(
            SHOES,
            steps.map((step, i) =>
                thingNow(
                    step,
                    { line: 1, piece: i + 1 },
                    { since_ms, by: 'jun' },
                ),
            ),
        ),
    ],
    releases: [],
    items: [
        bought('service', 'Shoe cleaning', {
            quantity: steps.length,
            queue_id: SHOES.id,
        }),
    ],
    runs: [],
    void: null,
    owed: null,
    released: null,
    ...more,
});
