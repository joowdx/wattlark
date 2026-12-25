import { queues } from '@/lib/routes';
import { statusText } from '@/lib/labels';
import { spokenMoney } from '@/lib/money';
import {
    dayText,
    localDate,
    shortSpanText,
    spanText,
    timeOfDay,
} from '@/lib/time';
import type {
    Labels,
    OrderRow,
    QueueMachine,
    RunKind,
    RunRow,
    RunSent,
    SoldItem,
    SoldPackage,
    Stage,
} from '@/types';

/** The groups of the queue, in the order the clothes go through them. */
const GROUPS: [Stage, string][] = [
    ['to_wash', 'To wash'],
    ['washing', 'Washing'],
    ['to_dry', 'To dry'],
    ['drying', 'Drying'],
    ['to_fold', 'To fold and pack'],
    ['ready', 'Ready'],
    ['released', 'Released'],
];
const NAMES = Object.fromEntries(GROUPS) as Record<Stage, string>;

export const stageText = (stage: Stage) => NAMES[stage];

export type QueueGroup = { stage: Stage; name: string; orders: OrderRow[] };

/**
 * The queue by stage, the longest waiting first; a stage with no order is left out. Of released
 * orders the last one is first.
 */
export function queueGroups(orders: OrderRow[]): QueueGroup[] {
    return GROUPS.map(([stage, name]) => ({
        stage,
        name,
        orders: orders
            .filter((o) => o.stage === stage)
            .toSorted((a, b) =>
                stage === 'released'
                    ? b.since_ms - a.since_ms
                    : a.since_ms - b.since_ms,
            ),
    })).filter((group) => group.orders.length > 0);
}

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
function soldNames(runs: RunRow[]): string[] {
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

/** What was bought in a package, or outside one. */
export type Bought = { package: SoldPackage | null; items: SoldItem[] };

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

function allOf(items: SoldItem[]): SoldPackage | null {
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
          }
        : null;
}

function added(items: SoldItem[]): SoldItem[] {
    const things = new Map<string, SoldItem>();

    for (const item of items) {
        const key = `${item.kind} ${item.name}`;
        const quantity = (things.get(key)?.quantity ?? 0) + item.quantity;
        things.set(key, { ...(things.get(key) ?? item), quantity });
    }

    return [...things.values()];
}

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

/** The sold runs nobody marked, washes first. */
export const unmarkedRuns = ({ runs }: OrderRow) =>
    runs
        .filter((r) => r.state === 'waiting')
        .toSorted((a, b) => b.kind.localeCompare(a.kind) || a.no - b.no);

type Said = { shown: string; spoken: string };
const same = (text: string): Said => ({ shown: text, spoken: text });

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

/** What the steps and the machines say of an order, one line each, for the eye and for a screen reader. */
export function statusLines(
    order: OrderRow,
    machines: QueueMachine[],
    labels: Labels,
    now: number,
    tz: string,
): Said[] {
    if (order.released) {
        const at = momentText(order.released.ms, now, tz);

        return [{ shown: `Released ${at}`, spoken: `released ${at}` }];
    }

    const inside = order.runs.filter((r) => r.state === 'in');
    const waited = now - order.since_ms;

    return [
        ...startedLine(order.runs, 'washer', 'washes'),
        ...startedLine(order.runs, 'dryer', 'dries'),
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

/** The whole row as one item for a screen reader. */
export function spokenOrder(order: OrderRow, lines: Said[]): string {
    const waiting = !order.released && soldText(unmarkedRuns(order));

    return [
        `Order ${order.number}`,
        order.name,
        !order.released && stageText(order.stage).toLowerCase(),
        waiting,
        ...lines.map((line) => line.spoken),
        order.owed && `not paid ${spokenMoney(order.owed)}`,
        order.void && VOID_TEXT[order.void].toLowerCase(),
    ]
        .filter(Boolean)
        .join(', ');
}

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
