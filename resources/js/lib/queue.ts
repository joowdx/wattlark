import { strictest } from '@/lib/asks';
import { queues } from '@/lib/routes';
import { statusText } from '@/lib/labels';
import {
    dayText,
    localDate,
    shortSpanText,
    spanText,
    timeOfDay,
} from '@/lib/time';
import type {
    Asks,
    Labels,
    NoPhoto,
    OrderRow,
    PartNow,
    QueueMachine,
    RunKind,
    RunRow,
    RunSent,
    SaleAddOn,
    SaleLine,
    SalePart,
    ServicePhoto,
    SoldAddOn,
    SoldItem,
    SoldPackage,
    Stage,
} from '@/types';

/** The groups of the queue, in the order an order goes through them. */
export const GROUPS: [Stage, string][] = [
    ['to_wash', 'To wash'],
    ['washing', 'Washing'],
    ['to_dry', 'To dry'],
    ['drying', 'Drying'],
    ['to_fold', 'To fold and pack'],
    ['to_do', 'To do'],
    ['in_progress', 'In progress'],
    ['ready', 'Ready'],
    ['released', 'Released'],
];
const NAMES = Object.fromEntries(GROUPS) as Record<Stage, string>;

export const stageText = (stage: Stage) => NAMES[stage];

/** Whether a search finds the order: by how its number starts, or by any part of its name. */
export function isFound(
    { number, name }: Pick<OrderRow, 'number' | 'name'>,
    query: string,
): boolean {
    const sought = query.trim().toLocaleLowerCase();

    return (
        String(number).startsWith(sought) ||
        (name ?? '').toLocaleLowerCase().includes(sought)
    );
}

/** `today, 2:05 PM`, or `Dec 3, 2:05 PM`. */
export function momentText(ms: number, now: number, tz: string): string {
    const day =
        localDate(ms, tz) === localDate(now, tz) ? 'today' : dayText(ms, tz);

    return `${day}, ${timeOfDay(ms, tz, false)}`;
}

/** The runs by what they were sold as, with how many: `Wash`, `2 × Dry`. */
export function soldNames(runs: RunRow[]): string[] {
    const items = [...new Set(runs.map((r) => r.item))];

    return items.map((item) => {
        const n = runs.filter((r) => r.item === item).length;

        return n === 1 ? item : `${n} × ${item}`;
    });
}

/** What was sold of these runs: `Wash, 2 × Dry`. */
export const soldText = (runs: RunRow[]) => soldNames(runs).join(', ');

/** How many letters of names have room in two lines of a narrow row. */
const TWO_LINES = 40;

/** The names of what still waits, as far as a row has room for them, and how many more there are. */
export function waitingNames(order: OrderRow) {
    const names = soldNames(unmarkedRuns(order));
    const over = names.findIndex(
        (_, i) => i > 0 && names.slice(0, i + 1).join(', ').length > TWO_LINES,
    );
    const shown = over === -1 ? names : names.slice(0, over);

    return { shown: shown.join(', '), more: names.length - shown.length };
}

/** A run by what it was sold as, with its number when the order has that name more than once. */
export function runName({ item, no }: RunRow, runs: RunRow[]): string {
    return runs.filter((r) => r.item === item).length > 1
        ? `${item} ${no}`
        : item;
}

/** One of what was sold, with its own photos. */
export type Single = {
    key: string;
    line: number;
    part: number | null;
    piece: number;
    /** As the strictest of its own and of what was taken with it (024). */
    asks: Asks;
    /** Whether its photos can still be changed. */
    open: boolean;
    photos: ServicePhoto[];
    /** Why it has none although one was required. */
    no_photo: NoPhoto | null;
    /** What was taken with it, each once (024). */
    add_ons: TakenWith[];
};

/** Something taken with a single item; the queue has no prices. */
export type TakenWith = SoldAddOn | SaleAddOn;

/** The same thing sold on one line or several, and each single one of it in the order sold. */
export type SoldThing = SoldItem & { singles: Single[] };

/** What the rows of its single items need. */
export type SoldSingles = Pick<SoldThing, 'name' | 'singles'> & {
    package: Pick<SoldPackage, 'name'> | null;
};

/** What was bought in a package, or outside one. */
export type Bought = {
    package: (SoldPackage & { singles: Single[] }) | null;
    items: SoldThing[];
};

/**
 * What was bought, a package's things together: two lines of one package are one with how many there
 * were, and the same thing is one of them.
 */
export function boughtTogether(items: SoldItem[]): Bought[] {
    const names = [...new Set(items.map((item) => item.package?.name))];

    return names.map((name) => {
        const inIt = items.filter((item) => item.package?.name === name);

        return { package: allOf(inIt), items: added(inIt) };
    });
}

function allOf(items: SoldItem[]): Bought['package'] {
    const lines = new Map(
        items.flatMap((i) =>
            i.package ? [[i.package.line_no, i.package]] : [],
        ),
    );
    const [first, ...rest] = lines.values();

    return first
        ? {
              ...first,
              quantity: rest.reduce((n, l) => n + l.quantity, first.quantity),
              singles: [first, ...rest].flatMap((line) =>
                  packagesOf(line, items),
              ),
          }
        : null;
}

function added(items: SoldItem[]): SoldThing[] {
    const things = new Map<string, SoldThing>();

    for (const item of items) {
        const key = `${item.kind} ${item.name}`;
        const same = things.get(key);
        things.set(key, {
            ...(same ?? item),
            quantity: (same?.quantity ?? 0) + item.quantity,
            singles: [...(same?.singles ?? []), ...singlesOf(item)],
        });
    }

    return [...things.values()];
}

/** Each of the packages of one line, with what was taken with it. */
export const packagesOf = (line: SoldPackage, items: SoldItem[]): Single[] => {
    const taken = items
        .filter((item) => item.package?.line_no === line.line_no)
        .flatMap(({ add_ons }) => add_ons);

    return Array.from({ length: line.quantity }, (_, i) => {
        const piece = i + 1;
        const own = taken.filter((a) => a.piece === piece);

        return {
            key: `${line.line_no}-package-${piece}`,
            line: line.line_no,
            part: null,
            piece,
            asks: strictest(own.map((a) => a.asks_photo)),
            // The photos of a package itself are only to look at.
            open: false,
            photos: line.photos.filter((photo) => photo.piece === piece),
            no_photo: own.find((a) => a.no_photo)?.no_photo ?? null,
            add_ons: eachOnce(own),
        };
    });
};

/** The same one that was sold with the order and again later is one with how many there are. */
const eachOnce = (taken: SoldAddOn[]): SoldAddOn[] =>
    [...new Set(taken.map(({ item_id }) => item_id))].map((id) => {
        const same = taken.filter(({ item_id }) => item_id === id);

        return {
            ...same[0],
            quantity: same.reduce((n, { quantity }) => n + quantity, 0),
        };
    });

/** The names of what was taken on top in an order, each once. */
export const addOnNames = ({ items }: Pick<OrderRow, 'items'>) => [
    ...new Set(items.flatMap((i) => i.add_ons.map((a) => a.item_name))),
];

/** Two of the names, and how many more there are: `Rush Service, Laces and 2 more`. */
export function shortNames(names: string[]): string {
    const more = names.length - 2;

    return names.slice(0, 2).join(', ') + (more > 0 ? ` and ${more} more` : '');
}

/** What was taken with the item itself: that of its package only comes with the first item in it. */
export const ownAddOns = ({ package: within, add_ons }: SoldItem) =>
    within ? [] : add_ons;

export const singlesOf = (item: SoldItem): Single[] =>
    Array.from({ length: item.quantity }, (_, i) => {
        const { line, part } = item;
        const piece = i + 1;
        const taken = ownAddOns(item).filter((a) => a.piece === piece);
        const asks = strictest([item, ...taken].map((s) => s.asks_photo));

        return {
            key: `${line}-${part ?? 0}-${piece}`,
            line,
            part,
            piece,
            asks,
            open: item.open_pieces.includes(piece) && asks !== 'no',
            photos: item.photos.filter((photo) => photo.piece === piece),
            no_photo:
                [item, ...taken].find((s) => s.no_photo)?.no_photo ?? null,
            add_ons: eachOnce(taken),
        };
    });

/** The line of a sale and what is in its package, each with its single items, only to look at. */
export function soldSingles(line: SaleLine): SoldSingles[] {
    const singles = (
        { photos, no_photo }: SaleLine | SalePart,
        part: number | null,
        quantity: number,
        add_ons: SaleAddOn[] = [],
    ): Single[] =>
        Array.from(
            { length: photos.length + add_ons.length && quantity },
            (_, i) => {
                const taken = add_ons.filter((a) => a.piece === i + 1);

                return {
                    key: `${part ?? 0}-${i + 1}`,
                    line: 0,
                    part,
                    piece: i + 1,
                    asks: 'no',
                    open: false,
                    photos: photos.filter((photo) => photo.piece === i + 1),
                    no_photo:
                        no_photo ??
                        taken.find((a) => a.no_photo)?.no_photo ??
                        null,
                    add_ons: taken,
                };
            },
        );

    return [
        {
            name: line.item_name,
            package: null,
            singles: singles(line, null, line.quantity, line.add_ons),
        },
        ...line.parts.map((part, i) => ({
            name: part.item_name,
            package: { name: line.item_name },
            singles: singles(part, i + 1, line.quantity * part.quantity),
        })),
    ];
}

/** Nothing of the laundry waits for a machine: what is left is to pack it. */
export const isDone = ({ stage }: PartNow) =>
    stage === 'drying' || stage === 'to_fold';

/** The queue with this order's sheet open. */
export const orderInQueue = (shopId: string, orderId: string) =>
    `${queues.show.url(shopId)}?order=${orderId}`;

export const orderText = ({
    number,
    name,
}: Pick<OrderRow, 'number' | 'name'>) =>
    name ? `${number} ${name}` : `${number}`;

/** The same with the word before it, where the list is not one of orders. */
export const orderTitle = ({
    number,
    name,
}: Pick<OrderRow, 'number' | 'name'>) =>
    name ? `Order ${number} · ${name}` : `Order ${number}`;

/** What a step names a run by. */
export const runOf = ({ kind, no }: RunRow): RunSent => ({ kind, no });

export type Load = {
    no: number;
    wash?: RunRow;
    dry?: RunRow;
    /** Its dry belongs to an earlier load too, which has the buttons for it. */
    shared: boolean;
};

/**
 * The bags an order goes through the machines as: a dry follows the wash of its number, and the last
 * dry every wash above it (014 research R3).
 */
export function loadsOf({ runs }: Pick<OrderRow, 'runs'>): Load[] {
    const of = (kind: RunKind) =>
        runs.filter((r) => r.kind === kind).toSorted((a, b) => a.no - b.no);
    const washes = of('washer');
    const dries = of('dryer');

    return Array.from(
        { length: Math.max(washes.length, dries.length) },
        (_, i) => ({
            no: i + 1,
            wash: washes[i],
            dry: dries[i] ?? dries.at(-1),
            shared: i >= dries.length,
        }),
    );
}

/** What a load was sold as: `Hot wash, Dry`. */
export const loadText = ({ wash, dry }: Load) =>
    [wash, dry].flatMap((run) => run?.item ?? []).join(', ');

/** `Hot wash in Washer 1`. */
export const runInMachine = ({ item, machine }: RunRow) =>
    `${item} in ${machine?.name ?? 'an unknown machine'}`;

/** The load's run that is in a machine, or else the next one that waits for one. */
export function currentRun({ wash, dry, shared }: Load) {
    const own = shared ? undefined : dry;
    const inside = [wash, own].find((r) => r?.state === 'in');
    const waiting = [wash, dry].find((r) => r?.state === 'waiting');

    return { inside, waiting };
}

/** The release that a wash or a dry went home with. */
export const releaseOfRun = (
    { releases }: Pick<OrderRow, 'releases'>,
    { kind, no }: RunSent,
) =>
    releases.find(({ things }) =>
        things.some((t) => 'run' in t && t.run === kind && t.no === no),
    );

/** The washes and dries that are still in the shop. */
const runsLeft = (order: OrderRow) =>
    order.runs.filter((run) => !releaseOfRun(order, run));

/** The sold runs nobody marked, washes first. */
export const unmarkedRuns = (order: OrderRow) =>
    runsLeft(order)
        .filter((r) => r.state === 'waiting')
        .toSorted((a, b) => b.kind.localeCompare(a.kind) || a.no - b.no);

/** One line for the eye, and for a screen reader. */
export type Said = { shown: string; spoken: string };
export const same = (text: string): Said => ({ shown: text, spoken: text });

/** Where a run is and what its machine does. */
function machineLine(
    run: RunRow,
    machines: QueueMachine[],
    labels: Labels,
    now: number,
): Said {
    if (run.again) {
        return same(`Taken out of ${run.machine?.name}, or still in it?`);
    }

    const name = runInMachine(run);

    if (run.finished_ms !== null) {
        const ago = now - run.finished_ms;

        return {
            shown: `${name}, finished ${shortSpanText(ago)} ago`,
            spoken: `${name}, finished ${spanText(ago)} ago`,
        };
    }

    const code = machines.find((m) => m.id === run.machine?.id)?.status.code;
    const isOldRun =
        run.old_run_until_ms !== null && now < run.old_run_until_ms;

    // What it does or did is of other work, from before these clothes were put in.
    return code === undefined || code === 'finished' || isOldRun
        ? same(name)
        : same(`${name}, ${statusText(labels, code).toLowerCase()}`);
}

function startedLine(runs: RunRow[], kind: RunKind, plural: string) {
    const all = runs.filter((r) => r.kind === kind && r.state !== 'not_done');
    const started = all.filter((r) => r.state !== 'waiting').length;

    return started > 0 && started < all.length
        ? [same(`${started} of ${all.length} ${plural} started`)]
        : [];
}

/** What the runs and the machines say of an order's laundry, one line each. */
export function laundryLines(
    order: OrderRow,
    machines: QueueMachine[],
    labels: Labels,
    now: number,
): Said[] {
    const runs = runsLeft(order);
    const inside = runs.filter((r) => r.state === 'in');
    const waited = now - (order.laundry ?? order).since_ms;

    return [
        ...startedLine(runs, 'washer', 'washes'),
        ...startedLine(runs, 'dryer', 'dries'),
        ...inside.map((run) => machineLine(run, machines, labels, now)),
        ...(inside.length === 0
            ? [
                  {
                      shown: `Waiting ${shortSpanText(waited)}`,
                      spoken: `waiting ${spanText(waited)}`,
                  },
              ]
            : []),
    ];
}

export const VOID_TEXT = { requested: 'Void requested', voided: 'Voided' };

/**
 * The machines of a kind to pick from. Those that stand still: the free ones first, then those of
 * which that is not known, then the ones that finished or hold an order.
 */
export function pickable(machines: QueueMachine[], kind: RunKind) {
    const ofKind = machines.filter((m) => m.kind === kind);
    const still = ofKind
        .filter((m) => m.status.code !== 'running')
        .toSorted((a, b) => placeOf(a) - placeOf(b));

    return {
        still,
        running: ofKind.filter((m) => m.status.code === 'running'),
        noneFree: ofKind.length > 0 && still.every((m) => placeOf(m) === USED),
    };
}

const [FREE, NOT_KNOWN, USED] = [0, 1, 2];

function placeOf({ orders, status }: QueueMachine): number {
    if (orders.length > 0 || status.code === 'finished') {
        return USED;
    }

    return status.code === 'idle' ? FREE : NOT_KNOWN;
}
