import { packagesOf, singlesOf } from '@/lib/queue';
import type { Single } from '@/lib/queue';
import type {
    LoadNow,
    OrderRow,
    RunRow,
    SoldItem,
    Stage,
    Thing,
    ThingNow,
} from '@/types';

// What a customer can take home by itself: a load of laundry, or a single item that a queue follows (028).

/** The tab of the washes and dries; the others go by the id of their queue. */
export const LAUNDRY = 'laundry';

export type OrderThing = {
    key: string;
    /** `laundry`, or the id of its queue. */
    part: string;
    /** What a mark or a release names. */
    things: Thing[];
    /** What it was sold as. */
    sold_as: string;
    /** Which of those of that name in the order; null when it has one. */
    no: number | null;
    /** What was taken with it, or what is in the load. */
    with: string;
    single: Single | null;
    picture: Pick<SoldItem, 'kind' | 'icon' | 'colour'>;
    /** A step of its queue, or one of the laundry's stages; it stays when it is out. */
    step: string;
    since_ms: number;
    by: string | null;
    /** The step as it was named when it was marked. */
    step_name: string;
    undoes_next: string | null;
    /** The id of its release. */
    released: string | null;
};

type Sold = Pick<OrderThing, 'sold_as' | 'no' | 'with' | 'picture'> & {
    single: Single;
};

const keyOf = (thing: Thing) =>
    'run' in thing
        ? `${thing.run}-${thing.no}`
        : `${thing.line}-${thing.part ?? 0}-${thing.piece}`;

/** All that can go home by itself, the laundry first. */
export function thingsOf(order: OrderRow): OrderThing[] {
    const sold = soldOf(order);
    const loads = order.laundry?.loads ?? [];

    return [
        ...loads.map((load) => loadOf(order, load, loads.length)),
        ...order.queues.flatMap(({ queue_id, things }) =>
            things.map((now) => followed(now, queue_id, sold)),
        ),
    ];
}

function followed(
    { thing, ...now }: ThingNow,
    part: string,
    sold: Map<string, Sold>,
): OrderThing {
    const key = keyOf(thing);
    const what = sold.get(key) ?? {
        sold_as: 'Item',
        no: null,
        with: '',
        single: null,
        picture: { kind: 'service', icon: null, colour: null },
    };

    return { ...what, ...now, key, part, things: [thing] };
}

function loadOf(
    order: OrderRow,
    { no, things, released }: LoadNow,
    of: number,
): OrderThing {
    const runs = order.runs.filter((run) =>
        things.some((t) => 'run' in t && t.run === run.kind && t.no === run.no),
    );

    return {
        key: `load-${no}`,
        part: LAUNDRY,
        things,
        sold_as: 'Load',
        no: of > 1 ? no : null,
        with: runs.map(({ item }) => item).join(', '),
        single: null,
        picture: { kind: runs[0]?.kind ?? 'washer', icon: null, colour: null },
        step: order.laundry?.stage === 'ready' ? 'ready' : loadStage(runs),
        since_ms: order.laundry?.since_ms ?? order.since_ms,
        by: null,
        step_name: '',
        undoes_next: null,
        released,
    };
}

function loadStage(runs: RunRow[]): Stage {
    const has = (kind: RunRow['kind'], state: RunRow['state']) =>
        runs.some((run) => run.kind === kind && run.state === state);

    if (has('washer', 'waiting')) {
        return 'to_wash';
    }

    if (has('washer', 'in')) {
        return 'washing';
    }

    if (has('dryer', 'waiting')) {
        return 'to_dry';
    }

    return has('dryer', 'in') ? 'drying' : 'to_fold';
}

/** Every single item and every package of an order, by the key of its thing. */
function soldOf({ items }: Pick<OrderRow, 'items'>): Map<string, Sold> {
    const packages = new Map(
        items.flatMap((i) =>
            i.package ? [[i.package.line_no, i.package]] : [],
        ),
    );
    const all = [
        ...items.flatMap((item) =>
            singlesOf(item).map((single) => ({ ...pictured(item), single })),
        ),
        ...[...packages.values()].flatMap((line) =>
            packagesOf(line, items).map((single) => ({
                ...pictured({ ...line, kind: 'package' }),
                single,
            })),
        ),
    ];

    return new Map(
        all.map((one) => {
            const { line, part, piece, add_ons } = one.single;
            const same = all.filter(({ sold_as }) => sold_as === one.sold_as);

            return [
                keyOf({ line, part: part ?? undefined, piece }),
                {
                    ...one,
                    no: same.length > 1 ? same.indexOf(one) + 1 : null,
                    with: add_ons.map((a) => a.item_name).join(', '),
                },
            ];
        }),
    );
}

const pictured = ({
    name,
    kind,
    icon,
    colour,
}: Pick<SoldItem, 'name' | 'kind' | 'icon' | 'colour'>) => ({
    sold_as: name,
    picture: { kind, icon, colour },
});

export const thingName = ({
    sold_as,
    no,
}: Pick<OrderThing, 'sold_as' | 'no'>) =>
    no === null ? sold_as : `${sold_as} ${no}`;

/** What of an order is still in the shop, of one part or of all. */
export const leftOf = (order: OrderRow, part?: string) =>
    order.released
        ? []
        : thingsOf(order).filter(
              (t) => t.released === null && (!part || t.part === part),
          );

export const isReady = ({ step }: OrderThing) => step === 'ready';

export const sentThings = (things: OrderThing[]) =>
    things.flatMap((t) => t.things);

/** `2 × Shoe Cleaning, Ironing`. */
export function countedNames(things: OrderThing[]): string {
    return [...new Set(things.map((t) => t.sold_as))]
        .map((name) => {
            const n = things.filter((t) => t.sold_as === name).length;

            return n === 1 ? name : `${n} × ${name}`;
        })
        .join(', ');
}

/** `1 of 3: Shoe Cleaning 2` for some of what an order has in a queue, else all their names. */
export function someNames(here: OrderThing[], all: OrderThing[]): string {
    if (here.length === all.length) {
        return countedNames(all);
    }

    const names = [...new Set(here.map((t) => t.sold_as))].map((name) => {
        const numbers = here.flatMap((t) =>
            t.sold_as === name && t.no !== null ? [t.no] : [],
        );

        return numbers.length > 0 ? `${name} ${numbers.join(', ')}` : name;
    });

    return `${here.length} of ${all.length}: ${names.join(', ')}`;
}

/** The names of what a release or a mark was of, as the order has them. */
export function namesOf(order: OrderRow, things: Thing[]): string {
    const keys = new Set(things.map(keyOf));

    return thingsOf(order)
        .filter((t) => t.things.some((thing) => keys.has(keyOf(thing))))
        .map(thingName)
        .join(', ');
}

/** The photos of these things that can be seen. */
export const photosOf = (things: OrderThing[]) =>
    things
        .flatMap(({ single }) => single?.photos ?? [])
        .filter(({ state }) => state === 'here' || state === 'changed');

/**
 * Whether a single item left the shop: by its own release, that of its load, or for a package when all
 * that is followed of it is out.
 */
export function isOut(order: OrderRow, { key, line, part, piece }: Single) {
    if (order.released) {
        return true;
    }

    const things = thingsOf(order);

    if (key.includes('package')) {
        const own = things.filter((t) => isOfPackage(order, t, line, piece));

        return own.length > 0 && own.every((t) => t.released !== null);
    }

    const run = runOfSingle(order, line, part, piece);
    const own = things.find((t) =>
        t.things.some(
            (thing) =>
                keyOf(thing) ===
                (run ? keyOf(run) : `${line}-${part ?? 0}-${piece}`),
        ),
    );

    return own !== undefined && own.released !== null;
}

/** Which wash or dry of the order a sold one is: they are numbered in the order sold. */
function runOfSingle(
    { items }: OrderRow,
    line: number,
    part: number | null,
    piece: number,
): Thing | undefined {
    const kind = items.find((i) => i.line === line && i.part === part)?.kind;

    if (kind !== 'washer' && kind !== 'dryer') {
        return undefined;
    }

    const at = items
        .filter((item) => item.kind === kind)
        .flatMap(singlesOf)
        .findIndex(
            (s) => s.line === line && s.part === part && s.piece === piece,
        );

    return { run: kind, no: at + 1 };
}

/** What is in one of the packages of a line: each has the same share of every part. */
function isOfPackage(
    order: OrderRow,
    { things }: OrderThing,
    line: number,
    piece: number,
): boolean {
    const keys = new Set(
        order.items
            .filter((item) => item.package?.line_no === line)
            .flatMap((item) => {
                const share = item.quantity / item.package!.quantity;

                return singlesOf(item)
                    .filter((s) => Math.ceil(s.piece / share) === piece)
                    .map((s) =>
                        keyOf(
                            runOfSingle(order, s.line, s.part, s.piece) ?? {
                                line: s.line,
                                part: s.part ?? undefined,
                                piece: s.piece,
                            },
                        ),
                    );
            }),
    ).add(keyOf({ line, piece }));

    return things.some((thing) => keys.has(keyOf(thing)));
}
