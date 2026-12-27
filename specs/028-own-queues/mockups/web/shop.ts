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
/** What an order has in one queue, and where that is. */
export type Part = { in: string; at: string; marks: Mark[] };
/** What a customer can take home by itself: a single item, or a load. */
export type Thing = {
    key: string;
    in: string;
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
    parts: Part[];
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
const load = (no: number, what: string, release?: number): Thing => ({
    key: `load-${no}`,
    in: LAUNDRY,
    name: 'Load',
    no,
    with: what,
    release,
});
const single = (queue: string, item: string, name: string, no?: number, more: Partial<Thing> = {}): Thing => ({
    key: `${item}-${no ?? 1}`,
    in: queue,
    name,
    no,
    item,
    ...more,
});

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
            parts: [
                { in: LAUNDRY, at: 'washing', marks: [mark('Washing', '1:50 PM', 'Jun')] },
                { in: 'shoes', at: 'ready', marks: [mark('Cleaning', '10:15 AM'), mark('Drying', '11:40 AM'), mark('Ready', '1:45 PM', 'Jun')] },
            ],
            things: [load(1, 'Wash, Dry'), load(2, 'Wash, Dry'), single('shoes', 'shoe', 'Shoe Cleaning', 1, { with: 'Water Repellent' }), single('shoes', 'shoe', 'Shoe Cleaning', 2)],
        },
        {
            no: 30, name: 'Carla', owed: '₱398.00', releases: [],
            parts: [{ in: 'shoes', at: 'shoes-0', marks: [] }],
            things: [single('shoes', 'shoe', 'Shoe Cleaning', 1), single('shoes', 'shoe', 'Shoe Cleaning', 2)],
        },
        {
            no: 29, name: 'Mark', releases: [],
            parts: [{ in: 'shoes', at: 'shoes-1', marks: [mark('Cleaning', '12:20 PM', 'Jun')] }],
            things: [single('shoes', 'shoe', 'Shoe Cleaning')],
        },
        {
            no: 28, name: 'Ben', releases: [],
            parts: [{ in: 'big', at: 'big-2', marks: [mark('Soaking', '9:10 AM'), mark('Washing', '11:05 AM')] }],
            things: [single('big', 'blanket', 'Blanket Cleaning')],
        },
        {
            no: 27, name: 'Liza', releases: [{ id: 1, when: '1:20 PM', by: 'Jun' }],
            parts: [
                { in: LAUNDRY, at: 'drying', marks: [mark('Washing', '12:05 PM'), mark('Drying', '1:10 PM')] },
                { in: 'shoes', at: 'ready', marks: [mark('Cleaning', '9:30 AM'), mark('Drying', '10:20 AM'), mark('Ready', '12:50 PM')] },
            ],
            things: [load(1, 'Wash, Dry'), single('shoes', 'shoe', 'Shoe Cleaning', undefined, { release: 1 })],
        },
        {
            no: 26, name: 'Joy', releases: [],
            parts: [{ in: 'ironing', at: 'ironing-0', marks: [] }],
            things: [single('ironing', 'iron', 'Ironing')],
        },
        {
            no: 25, name: 'Rico', releases: [],
            parts: [{ in: 'shoes', at: 'shoes-2', marks: [mark('Cleaning', '10:40 AM'), mark('Drying', '1:05 PM', 'Jun')] }],
            things: [single('shoes', 'shoe', 'Shoe Cleaning', 1), single('shoes', 'shoe', 'Shoe Cleaning', 2)],
        },
        {
            no: 24, name: 'Lito', releases: [],
            parts: [
                { in: LAUNDRY, at: 'ready', marks: [mark('Washing', '9:00 AM'), mark('Drying', '9:50 AM'), mark('Ready', '1:10 PM')] },
                { in: 'ironing', at: 'ready', marks: [mark('Ready', '1:30 PM', 'Jun')] },
            ],
            things: [load(1, 'Wash, Dry'), load(2, 'Wash, Dry'), single('ironing', 'iron', 'Ironing')],
        },
        {
            no: 22, name: 'Paolo', releases: [{ id: 1, when: '11:15 AM', by: 'Ana' }],
            parts: [{ in: 'shoes', at: 'ready', marks: [mark('Cleaning', '8:30 AM'), mark('Drying', '9:20 AM'), mark('Ready', '10:05 AM')] }],
            things: [single('shoes', 'shoe', 'Shoe Cleaning', 1, { release: 1 }), single('shoes', 'shoe', 'Shoe Cleaning', 2), single('shoes', 'shoe', 'Shoe Cleaning', 3)],
        },
        {
            no: 20, name: 'Nina', releases: [{ id: 1, when: '10:40 AM', by: 'Jun' }],
            parts: [{ in: 'shoes', at: 'ready', marks: [mark('Cleaning', '8:10 AM'), mark('Drying', '8:50 AM'), mark('Ready', '10:00 AM')] }],
            things: [single('shoes', 'shoe', 'Shoe Cleaning', undefined, { release: 1 })],
        },
    ],
};

export const queueName = (shop: Shop, id: string) =>
    id === LAUNDRY ? 'Laundry' : (shop.queues.find((q) => q.id === id)?.name ?? '');
export const stepsOf = (shop: Shop, id: string): Step[] =>
    id === LAUNDRY ? [...LOAD_STEPS, READY] : [...(shop.queues.find((q) => q.id === id)?.steps ?? []), READY];
export const thingName = (t: Thing) => (t.no ? `${t.name} ${t.no}` : t.name);
export const partOf = (o: Order, queue: string) => o.parts.find((p) => p.in === queue);
export const stepName = (shop: Shop, o: Order, queue: string) =>
    stepsOf(shop, queue).find((s) => s.id === partOf(o, queue)?.at)?.name ?? '';
export const left = (o: Order, queue?: string) =>
    o.things.filter((t) => !t.release && (!queue || t.in === queue));
export const isReady = (o: Order, t: Thing) => partOf(o, t.in)?.at === READY.id;
export const waiting = (shop: Shop, queue: string) => shop.orders.filter((o) => left(o, queue).length > 0);
/** The queues with a service on the price list or an order not released. */
export const tabs = (shop: Shop) => [
    LAUNDRY,
    ...shop.queues.filter((q) => shop.items.some((i) => i.queue === q.id) || waiting(shop, q.id).length > 0).map((q) => q.id),
];

/** What the next mark of a part says. */
export function nextMark(shop: Shop, part: Part) {
    const all = stepsOf(shop, part.in);
    const at = all.findIndex((s) => s.id === part.at);
    const to = all[at + 1];

    if (!to) {
        return undefined;
    }

    if (part.in === LAUNDRY) {
        return { to, text: LOAD_STEPS[at].mark };
    }

    return { to, text: to === READY ? 'Done' : at === 0 ? 'Start' : to.name };
}

/** "Shoe Cleaning 1, Shoe Cleaning 2" as "2 × Shoe Cleaning". */
export function countedNames(things: Thing[]) {
    const names = [...new Set(things.map((t) => t.name))];

    return names.map((name) => {
        const n = things.filter((t) => t.name === name).length;

        return n > 1 ? `${n} × ${name}` : name;
    }).join(', ');
}
