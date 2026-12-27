import { counted } from '@/lib/labels';
import { spokenMoney } from '@/lib/money';
import {
    isReady,
    LAUNDRY,
    leftOf,
    photosOf,
    sentThings,
    someNames,
    thingsOf,
} from '@/lib/orderThings';
import type { OrderThing } from '@/lib/orderThings';
import {
    addOnNames,
    GROUPS,
    laundryLines,
    momentText,
    ownAddOns,
    same,
    soldText,
    stageText,
    unmarkedRuns,
    VOID_TEXT,
} from '@/lib/queue';
import type { Said } from '@/lib/queue';
import { dayText, localDate, timeOfDay } from '@/lib/time';
import type {
    Labels,
    OrderRow,
    Queue,
    QueueMachine,
    QueueStep,
    SoldItem,
    Stage,
    StepSent,
} from '@/types';

// The tabs of the Queue: the laundry, and each queue that the owner made (028).

/** `laundry`, or the id of a queue. */
export type Part = string;

const queueOf = (part: Part, queues: Queue[]) =>
    queues.find((q) => q.id === part);

export const partName = (part: Part, queues: Queue[]) =>
    part === LAUNDRY ? 'Laundry' : (queueOf(part, queues)?.name ?? 'Services');

export const partsOf = ({ laundry, queues }: OrderRow): Part[] => [
    ...(laundry ? [LAUNDRY] : []),
    ...queues.map((q) => q.queue_id),
];

/** All that an order had in this part is out of the shop. */
export const isPartOut = (order: OrderRow, part: Part) => {
    const things = thingsOf(order).filter((t) => t.part === part);

    return (
        order.released !== null ||
        (things.length > 0 && things.every((t) => t.released !== null))
    );
};

/** How many orders are not released in this part. */
export const waitingIn = (part: Part, orders: OrderRow[]) =>
    orders.filter((o) => partsOf(o).includes(part) && !isPartOut(o, part))
        .length;

/** Laundry, and each queue that has a service or an order in it, in the owner's order (AS3-1). */
export const tabsOf = (queues: Queue[], orders: OrderRow[]): Part[] => [
    LAUNDRY,
    ...queues
        .toSorted((a, b) => a.place - b.place)
        .filter(
            (q) =>
                (q.has_services && q.removed_ms === null) ||
                waitingIn(q.id, orders) > 0,
        )
        .map(({ id }) => id),
];

const READY = { id: 'ready', name: 'Ready' };

export const stepsInUse = (queue?: Pick<Queue, 'steps'>): QueueStep[] =>
    (queue?.steps ?? [])
        .filter((step) => step.removed_ms === null)
        .toSorted((a, b) => a.place - b.place);

/** The step where something is now: one that was removed gave its orders to the one before it. */
export function stepAt(queue: Queue | undefined, id: string) {
    const steps = queue?.steps ?? [];
    let step = steps.find((s) => s.id === id);

    while (step?.removed_ms && step.before_id !== null) {
        const { before_id } = step;
        step = steps.find((s) => s.id === before_id);
    }

    return step?.id ?? id;
}

export type NextStep = { to: string; name: string; text: string };

/** Where a thing goes from this step, and what the button says that takes it there (AS3-2). */
export function nextStep(
    queue: Queue | undefined,
    step: string,
): NextStep | null {
    const steps = stepsInUse(queue);
    const at = steps.findIndex((s) => s.id === stepAt(queue, step));

    if (at === -1) {
        return null;
    }

    const next = steps[at + 1];

    return next
        ? { to: next.id, name: next.name, text: at ? next.name : 'Start' }
        : { to: READY.id, name: READY.name, text: 'Done' };
}

/** What is sent to take these things of a queue from one step to the next. */
export function markOf(
    queue: Queue,
    from: string,
    { to }: NextStep,
    of: OrderThing[],
): StepSent {
    const mark = {
        queue_id: queue.id,
        from_step_id: stepAt(queue, from),
        things: sentThings(of),
    };

    return to === READY.id
        ? { step: 'finished', ...mark }
        : { step: 'started', ...mark, to_step_id: to };
}

/** What of an order is in this step of a queue. */
export const inStep = (order: OrderRow, queue: Queue, step: string) =>
    leftOf(order, queue.id).filter((t) => stepAt(queue, t.step) === step);

export function stepName({ part, step }: OrderThing, queues: Queue[]): string {
    if (part === LAUNDRY || step === READY.id) {
        return stageText(step as Stage);
    }

    const queue = queueOf(part, queues);
    const at = stepAt(queue, step);

    return queue?.steps.find((s) => s.id === at)?.name ?? '';
}

/** How the sign of a group is drawn: today's, or a stair lit up to a step of the owner's. */
export type Sign = { stage: Stage } | { stair: number };

export type QueueGroup = {
    id: string;
    name: string;
    sign: Sign;
    orders: OrderRow[];
};

/**
 * The orders by the stage of their laundry, or without it by their own, the longest waiting first; a
 * stage with no order is left out. Of released orders the last one is first.
 */
export function queueGroups(
    orders: OrderRow[],
    part?: typeof LAUNDRY,
): QueueGroup[] {
    const placed = orders.flatMap((order) => {
        const at = part ? order.laundry : order;

        return at ? [{ order, stage: at.stage, since_ms: at.since_ms }] : [];
    });

    return GROUPS.map(([stage, name]) => ({
        id: stage,
        name,
        sign: { stage },
        orders: placed
            .filter((p) => p.stage === stage)
            .toSorted((a, b) =>
                stage === 'released'
                    ? b.since_ms - a.since_ms
                    : a.since_ms - b.since_ms,
            )
            .map(({ order }) => order),
    })).filter((group) => group.orders.length > 0);
}

/** The steps of a queue, each with the orders that have something in it (AS3-8). */
export function stepGroups(orders: OrderRow[], queue: Queue): QueueGroup[] {
    return [...stepsInUse(queue), READY]
        .map(({ id, name }, at) => ({
            id,
            name,
            sign: signOf(id, at),
            orders: orders
                .map((order) => ({ order, here: inStep(order, queue, id) }))
                .filter(({ here }) => here.length > 0)
                .toSorted((a, b) => sinceOf(a.here) - sinceOf(b.here))
                .map(({ order }) => order),
        }))
        .filter((group) => group.orders.length > 0);
}

function signOf(id: string, at: number): Sign {
    if (id === READY.id) {
        return { stage: 'ready' };
    }

    return at === 0 ? { stage: 'to_do' } : { stair: at };
}

const sinceOf = (things: OrderThing[]) =>
    Math.min(...things.map((t) => t.since_ms));

/** The part an order stands for where all are together: one that its stage is of. */
export function mainPart(order: OrderRow, queues: Queue[]): Part {
    const { stage, laundry } = order;

    if (order.queues.length === 0 || laundry?.stage === stage) {
        return LAUNDRY;
    }

    const at = order.queues.find(
        ({ queue_id, step }) => stageAt(queue_id, step, queues) === stage,
    );

    return (at ?? order.queues[0]).queue_id;
}

function stageAt(part: Part, step: string, queues: Queue[]): Stage {
    if (step === 'ready' || step === 'released') {
        return step;
    }

    const queue = queueOf(part, queues);

    return stepsInUse(queue)[0]?.id === stepAt(queue, step)
        ? 'to_do'
        : 'in_progress';
}

/** What a row about this part of an order is of: what is in the step, else the furthest behind, else all. */
export function shownOf(
    order: OrderRow,
    part: Part,
    queues: Queue[],
    step?: string,
): OrderThing[] {
    const left = leftOf(order, part);
    const queue = queueOf(part, queues);

    if (left.length === 0) {
        return thingsOf(order).filter((t) => t.part === part);
    }

    if (!queue) {
        return left;
    }

    const now = order.queues.find((q) => q.queue_id === part)?.step;
    const here = inStep(order, queue, step ?? stepAt(queue, now ?? ''));

    return here.length > 0 ? here : left;
}

/** The last release that took something of this part. */
export function lastReleaseOf(order: OrderRow, part: Part) {
    const of = new Set(
        thingsOf(order).flatMap((t) =>
            t.part === part && t.released ? [t.released] : [],
        ),
    );

    return (
        order.releases
            .filter(({ id }) => of.has(id))
            .toSorted((a, b) => b.ms - a.ms)[0] ?? order.released
    );
}

/** The step of an order's part, or where the lowest of it is. */
export function partStep(order: OrderRow, part: Part, queues: Queue[]): string {
    if (isPartOut(order, part)) {
        return stageText('released');
    }

    if (part === LAUNDRY) {
        return stageText(order.laundry!.stage);
    }

    return stepName(shownOf(order, part, queues)[0], queues);
}

export function partSign(order: OrderRow, part: Part, queues: Queue[]): Sign {
    if (part === LAUNDRY || isPartOut(order, part)) {
        return {
            stage: isPartOut(order, part) ? 'released' : order.laundry!.stage,
        };
    }

    const queue = queueOf(part, queues);
    const now = order.queues.find((q) => q.queue_id === part)!.step;
    const at = stepsInUse(queue).findIndex((s) => s.id === stepAt(queue, now));

    return signOf(now, Math.max(at, 0));
}

/** How the other parts of an order stand that are still in the shop, one line each (AS3-4). */
export const otherPartsText = (
    order: OrderRow,
    part: Part,
    queues: Queue[],
): string[] =>
    order.released
        ? []
        : partsOf(order)
              .filter((other) => other !== part && !isPartOut(order, other))
              .map(
                  (other) =>
                      `${partName(other, queues)} · ${partStep(order, other, queues)}`,
              );

/** What of an order is out: `1 of 3 released`, and `Shoes released` for all of another part (AS4-4, AS4-6). */
export function outTexts(
    order: OrderRow,
    part: Part,
    queues: Queue[],
): string[] {
    if (order.released) {
        return [];
    }

    const all = thingsOf(order).filter((t) => t.part === part);
    const out = all.filter((t) => t.released !== null).length;

    return [
        ...(out > 0 && out < all.length
            ? [`${out} of ${all.length} released`]
            : []),
        ...partsOf(order)
            .filter((other) => other !== part && isPartOut(order, other))
            .map((other) => `${partName(other, queues)} released`),
    ];
}

/** Some of an order went home and some did not. */
export const isSomeOut = ({
    released,
    releases,
}: Pick<OrderRow, 'released' | 'releases'>) =>
    released === null && releases.length > 0;

/** Where an order is, of each part that it has: `Drying. Shoes: Cleaning`. */
export function whereText(order: OrderRow, queues: Queue[]): string {
    const parts = partsOf(order);

    if (parts.length < 2) {
        return parts.length === 0
            ? stageText(order.stage)
            : partStep(order, parts[0], queues);
    }

    return parts
        .map((part) =>
            part === LAUNDRY
                ? partStep(order, part, queues)
                : `${partName(part, queues)}: ${partStep(order, part, queues)}`,
        )
        .join('. ');
}

/** `Not ready: Shoe Cleaning 2 (Drying)`; null when all of them are. */
export function notReadyText(
    things: OrderThing[],
    queues: Queue[],
    name: (thing: OrderThing) => string,
): string | null {
    const behind = things.filter((t) => !isReady(t));

    return behind.length === 0
        ? null
        : `Not ready: ${behind.map((t) => `${name(t)} (${stepName(t, queues)})`).join(', ')}`;
}

/** `1:30 PM`, with the day when that is not today. */
export function clockText(ms: number, now: number, tz: string): string {
    const time = timeOfDay(ms, tz, false);

    return localDate(ms, tz) === localDate(now, tz)
        ? time
        : `${dayText(ms, tz)}, ${time}`;
}

/** What a row is about. */
export type RowOf = {
    order: OrderRow;
    part: Part;
    queues: Queue[];
    /** What the row names and shows. */
    here: OrderThing[];
};

/** What the steps and the machines say of what a row shows, one line each. */
export function statusLines(
    { order, part, here }: RowOf,
    machines: QueueMachine[],
    labels: Labels,
    now: number,
    tz: string,
): Said[] {
    if (isPartOut(order, part) || order.released) {
        const { ms, by } = lastReleaseOf(order, part)!;
        const at = `${momentText(ms, now, tz)}, by ${by}`;

        return [{ shown: `Released ${at}`, spoken: `released ${at}` }];
    }

    return part === LAUNDRY
        ? laundryLines(order, machines, labels, now)
        : [same(`Since ${clockText(sinceOf(here), now, tz)}`)];
}

/** What of a queue a row names; for the laundry the washes and dries that still wait. */
export function rowNames({ order, part, here }: RowOf): string {
    if (part === LAUNDRY) {
        return isPartOut(order, part) ? '' : soldText(unmarkedRuns(order));
    }

    return someNames(
        here,
        thingsOf(order).filter((t) => t.part === part),
    );
}

export const rowAddOns = ({ order, part, here }: RowOf): string[] =>
    part === LAUNDRY
        ? addOnNames(order)
        : addOnNames(order).filter((name) =>
              here.some((t) =>
                  t.single?.add_ons.some((a) => a.item_name === name),
              ),
          );

/** The whole row as one item for a screen reader; `more` is what only the row's place says. */
export function spokenOrder(
    row: RowOf,
    lines: Said[],
    more: (string | null)[] = [],
): string {
    const { order, part, queues, here } = row;
    const photos = part === LAUNDRY ? 0 : photosOf(here).length;
    const addOns = rowAddOns(row).join(', ');

    return [
        `Order ${order.number}`,
        order.name,
        !isPartOut(order, part) &&
            (part === LAUNDRY
                ? partStep(order, part, queues).toLowerCase()
                : stepName(here[0], queues)),
        rowNames(row),
        addOns && `add-ons: ${addOns}`,
        ...lines.map((line) => line.spoken),
        ...more,
        photos > 0 && counted(photos, 'photo'),
        order.owed && `not paid ${spokenMoney(order.owed)}`,
        order.void && VOID_TEXT[order.void].toLowerCase(),
    ]
        .filter(Boolean)
        .join(', ');
}

/** Until when the photos of an order can change, for each part that has any; empty without them. */
export function photosUntil({
    items,
    released,
    void: voided,
}: Pick<OrderRow, 'items' | 'released' | 'void'>): string[] {
    const isLaundry = ({ kind }: SoldItem) =>
        kind === 'washer' || kind === 'dryer';
    const isFollowed = (item: SoldItem) =>
        [item, ...ownAddOns(item)].some(({ queue_id }) => queue_id !== null);
    const asking = items.filter(
        (i) =>
            [i, ...ownAddOns(i)].some((s) => s.asks_photo !== 'no') &&
            (isFollowed(i) || isLaundry(i)),
    );

    if (asking.length === 0 || released || voided) {
        return [];
    }

    const open = asking.filter((i) => i.open_pieces.length > 0);
    const until = [
        open.some((i) => !isLaundry(i)) && 'you press Start',
        open.some(isLaundry) && 'the first load is in a machine',
    ].filter((when) => when !== false);

    return until.length === 0
        ? ['Started. The photos can no longer be changed.']
        : until.map(
              (when) =>
                  `Up to 5 photos each. They can be changed until ${when}.`,
          );
}
