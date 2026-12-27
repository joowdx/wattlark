import type { ItemKind } from '@/types';

export type Step = { id: string; name: string };
/** `steps` has the first step first; Ready and Released follow in every queue. */
export type Queue = { id: string; name: string; steps: Step[] };
export type SoldKind = ItemKind;
export type Item = {
    id: string;
    name: string;
    kind: SoldKind;
    price: string;
    icon?: string;
    colour?: number;
    variants?: boolean;
    addOn?: boolean;
    queue?: string;
};
export type Mark = { step: string; when: string; by: string };
/** What a customer can take home by itself: a single item with its own step, or a load. Loads go together. */
export type Thing = {
    key: string;
    in: string;
    at: string;
    marks: Mark[];
    name: string;
    no?: number;
    item?: string;
    with?: string;
    release?: number;
};
export type Release = { id: number; when: string; by: string; reason?: string };
export type Order = {
    no: number;
    name: string;
    owed?: string;
    things: Thing[];
    releases: Release[];
};
export type Shop = {
    kinds: SoldKind[];
    queues: Queue[];
    items: Item[];
    orders: Order[];
};

export const LAUNDRY = 'laundry';
export const READY: Step = { id: 'ready', name: 'Ready' };
export const LOAD_STEPS: (Step & { mark: string })[] = [
    { id: 'to_wash', name: 'To wash', mark: 'Put in washer' },
    { id: 'washing', name: 'Washing', mark: 'Taken out' },
    { id: 'to_dry', name: 'To dry', mark: 'Put in dryer' },
    { id: 'drying', name: 'Drying', mark: 'Taken out' },
    { id: 'to_fold', name: 'To fold', mark: 'Packed' },
];
export const KINDS: Record<SoldKind, string> = {
    washer: 'Wash',
    dryer: 'Dry',
    package: 'Packages',
    service: 'Services',
    product: 'Products',
};

const steps = (id: string, ...names: string[]) =>
    names.map((name, i) => ({ id: `${id}-${i}`, name }));
const mark = (step: string, when: string, by = 'Ana'): Mark => ({ step, when, by });
type Stand = [at: string, ...marks: Mark[]];
const load = (no: number, [at, ...marks]: Stand, release?: number): Thing => ({
    key: `load-${no}`,
    in: LAUNDRY,
    at,
    marks,
    name: 'Load',
    no,
    with: 'Wash, Dry',
    release,
});
const single = (queue: string, item: string, name: string, no: number | undefined, [at, ...marks]: Stand, more: Partial<Thing> = {}): Thing => ({
    key: `${item}-${no ?? 1}`,
    in: queue,
    at,
    marks,
    name,
    no,
    item,
    ...more,
});
const shoe = (no: number | undefined, stand: Stand, more?: Partial<Thing>) => single('shoes', 'shoe', 'Shoe Cleaning', no, stand, more);
const cleaning = (when: string, by?: string): Stand => ['shoes-1', mark('Cleaning', when, by)];
const airing = (clean: string, dry: string, by?: string): Stand => ['shoes-2', mark('Cleaning', clean), mark('Drying', dry, by)];
const shined = (clean: string, dry: string, ready: string, by?: string): Stand => ['ready', mark('Cleaning', clean), mark('Drying', dry), mark('Ready', ready, by)];
const TO_DO: Stand = ['shoes-0'];

export const SHOP: Shop = {
    kinds: ['washer', 'dryer', 'package', 'service', 'product'],
    queues: [
        { id: 'shoes', name: 'Shoes', steps: steps('shoes', 'To do', 'Cleaning', 'Drying') },
        { id: 'ironing', name: 'Ironing', steps: steps('ironing', 'To do') },
        { id: 'big', name: 'Blankets & curtains', steps: steps('big', 'To do', 'Soaking', 'Washing', 'Drying', 'Pressing', 'Folding') },
        { id: 'repairs', name: 'Repairs', steps: steps('repairs', 'To do', 'In progress') },
    ],
    items: [
        { id: 'wash', name: 'Wash', kind: 'washer', price: '₱70.00' },
        { id: 'dry', name: 'Dry', kind: 'dryer', price: '₱70.00' },
        { id: 'full', name: 'Full', kind: 'package', price: '₱180.00', colour: 7 },
        { id: 'shoe', name: 'Shoe Cleaning', kind: 'service', price: '₱199.00 to ₱399.00', icon: 'shoe', colour: 9, variants: true, queue: 'shoes' },
        { id: 'iron', name: 'Ironing', kind: 'service', price: '₱50.00', icon: 'iron', colour: 1, queue: 'ironing' },
        { id: 'fold', name: 'Folding', kind: 'service', price: '₱30.00', icon: 'folded', colour: 12 },
        { id: 'blanket', name: 'Blanket Cleaning', kind: 'service', price: '₱250.00', icon: 'blanket', colour: 5, queue: 'big' },
        { id: 'repel', name: 'Water Repellent', kind: 'service', price: '₱120.00', icon: 'stain', colour: 7, addOn: true },
        { id: 'ariel', name: 'Ariel', kind: 'product', price: '₱12.00', icon: 'sachet', colour: 9 },
        { id: 'downy', name: 'Downy', kind: 'product', price: '₱10.00', icon: 'conditioner', colour: 2 },
    ],
    orders: [
        {
            no: 31, name: 'Ana', releases: [],
            things: [
                load(1, ['washing', mark('Washing', '1:50 PM', 'Jun')]),
                load(2, ['washing', mark('Washing', '1:50 PM', 'Jun')]),
                shoe(1, shined('10:15 AM', '11:40 AM', '1:45 PM', 'Jun'), { with: 'Water Repellent' }),
                shoe(2, shined('10:50 AM', '12:10 PM', '1:55 PM')),
            ],
        },
        { no: 30, name: 'Carla', owed: '₱398.00', releases: [], things: [shoe(1, TO_DO), shoe(2, TO_DO)] },
        { no: 29, name: 'Mark', releases: [], things: [shoe(undefined, cleaning('12:20 PM', 'Jun'))] },
        {
            no: 28, name: 'Ben', releases: [],
            things: [single('big', 'blanket', 'Blanket Cleaning', undefined, ['big-2', mark('Soaking', '9:10 AM'), mark('Washing', '11:05 AM')])],
        },
        {
            no: 27, name: 'Liza', releases: [{ id: 1, when: '1:20 PM', by: 'Jun' }],
            things: [
                load(1, ['drying', mark('Washing', '12:05 PM'), mark('Drying', '1:10 PM')]),
                shoe(undefined, shined('9:30 AM', '10:20 AM', '12:50 PM'), { release: 1 }),
            ],
        },
        { no: 26, name: 'Joy', releases: [], things: [1, 2, 3, 4, 5, 6].map((no) => single('ironing', 'iron', 'Ironing', no, ['ironing-0'])) },
        {
            no: 25, name: 'Rico', releases: [],
            things: [shoe(1, airing('10:40 AM', '1:05 PM', 'Jun')), shoe(2, airing('11:30 AM', '1:40 PM'))],
        },
        {
            no: 24, name: 'Lito', releases: [],
            things: [
                load(1, ['ready', mark('Washing', '9:00 AM'), mark('Drying', '9:50 AM'), mark('Ready', '1:10 PM')]),
                load(2, ['ready', mark('Washing', '9:00 AM'), mark('Drying', '9:50 AM'), mark('Ready', '1:10 PM')]),
                single('ironing', 'iron', 'Ironing', undefined, ['ready', mark('Ready', '1:30 PM', 'Jun')]),
            ],
        },
        { no: 22, name: 'Paolo', releases: [], things: [shoe(1, cleaning('1:40 PM', 'Jun')), shoe(2, TO_DO), shoe(3, TO_DO)] },
        {
            no: 21, name: 'Dan', releases: [{ id: 1, when: '11:15 AM', by: 'Ana' }],
            things: [
                shoe(1, shined('8:30 AM', '9:20 AM', '10:05 AM'), { release: 1 }),
                shoe(2, shined('9:40 AM', '10:45 AM', '1:15 PM')),
                shoe(3, airing('11:10 AM', '12:40 PM', 'Jun')),
            ],
        },
        {
            no: 20, name: 'Nina', releases: [{ id: 1, when: '10:40 AM', by: 'Jun' }],
            things: [shoe(undefined, shined('8:10 AM', '8:50 AM', '10:00 AM'), { release: 1 })],
        },
    ],
};

export const queueName = (shop: Shop, id: string) =>
    id === LAUNDRY ? 'Laundry' : (shop.queues.find((q) => q.id === id)?.name ?? '');
export const stepsOf = (shop: Shop, id: string): Step[] =>
    id === LAUNDRY ? [...LOAD_STEPS, READY] : [...(shop.queues.find((q) => q.id === id)?.steps ?? []), READY];
export const thingName = (t: Thing) => (t.no ? `${t.name} ${t.no}` : t.name);
export const stepName = (shop: Shop, t: Thing) => stepsOf(shop, t.in).find((s) => s.id === t.at)?.name ?? '';
export const queuesOf = (o: Order) => [...new Set(o.things.map((t) => t.in))];
export const left = (o: Order, queue?: string) =>
    o.things.filter((t) => !t.release && (!queue || t.in === queue));
export const inStep = (o: Order, queue: string, step: string) => left(o, queue).filter((t) => t.at === step);
export const isReady = (t: Thing) => t.at === READY.id;
export const waiting = (shop: Shop, queue: string) => shop.orders.filter((o) => left(o, queue).length > 0);
/** The queues with a service on the price list or an order not released. */
export const tabs = (shop: Shop) => [
    LAUNDRY,
    ...shop.queues.filter((q) => shop.items.some((i) => i.queue === q.id) || waiting(shop, q.id).length > 0).map((q) => q.id),
];

/** What the button says that takes things of a queue from this step to the next. */
export function nextMark(shop: Shop, queue: string, step: string) {
    const all = stepsOf(shop, queue);
    const at = all.findIndex((s) => s.id === step);
    const to = all[at + 1];

    if (!to) {
        return undefined;
    }

    if (queue === LAUNDRY) {
        return { to, text: LOAD_STEPS[at].mark };
    }

    return { to, text: to === READY ? 'Done' : at === 0 ? 'Start' : to.name };
}

const change = (order: Order, keys: string[], to: (t: Thing) => Partial<Thing>): Order => ({
    ...order,
    things: order.things.map((t) => (keys.includes(t.key) ? { ...t, ...to(t) } : t)),
});
export const keysOf = (things: Thing[]) => things.map((t) => t.key);

/** The order with these things one step further. */
export const stepOn = (shop: Shop, order: Order, keys: string[]) =>
    change(order, keys, (t) => {
        const { to } = nextMark(shop, t.in, t.at)!;

        return { at: to.id, marks: [...t.marks, mark(to.name, '2:05 PM', 'Liza')] };
    });

/** The order with the last step of these things taken back. */
export const stepBack = (shop: Shop, order: Order, keys: string[]) =>
    change(order, keys, (t) => {
        const all = stepsOf(shop, t.in);

        return { at: all[all.findIndex((s) => s.id === t.at) - 1].id, marks: t.marks.slice(0, -1) };
    });

/** "Shoe Cleaning 1, Shoe Cleaning 2" as "2 × Shoe Cleaning". */
export function countedNames(things: Thing[]) {
    const names = [...new Set(things.map((t) => t.name))];

    return names.map((name) => {
        const n = things.filter((t) => t.name === name).length;

        return n > 1 ? `${n} × ${name}` : name;
    }).join(', ');
}

/** "1 of 3: Shoe Cleaning 2" for some of an order, "3 × Shoe Cleaning" for all of it. */
export function someNames(here: Thing[], all: Thing[]) {
    if (here.length === all.length) {
        return countedNames(all);
    }

    const names = [...new Set(here.map((t) => t.name))];
    const each = names.map((name) => [name, here.filter((t) => t.name === name && t.no).map((t) => t.no).join(', ')].join(' ').trim());

    return `${here.length} of ${all.length}: ${each.join(', ')}`;
}
