import { useEffect, useRef, useState } from 'react';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { ItemPicture } from './Prices';
import OrderSheet from './OrderSheet';
import type { Asks } from './OrderSheet';
import { StepSign } from './parts';
import { LAUNDRY, inStep, isReady, keysOf, left, nextMark, queueName, queuesOf, someNames, stepOn, stepsOf, tabs, waiting } from './shop';
import type { Order, Shop } from './shop';

type Props = { shop: Shop; start?: string; onChange: (shop: Shop) => void };

/** The Queue of the shop: a tab for Laundry and one for each queue in use. */
export default function QueuePage({ shop, start, onChange }: Props) {
    const [chosen, setChosen] = useState(start ?? LAUNDRY);
    const [query, setQuery] = useState('');
    const [open, setOpen] = useState<{ no: number; asks?: Asks }>();
    const strip = useRef<HTMLDivElement>(null);
    const all = tabs(shop);
    const queue = all.includes(chosen) ? chosen : LAUNDRY;
    useEffect(() => {
        strip.current?.querySelector('[data-state=active]')?.scrollIntoView({ block: 'nearest', inline: 'center' });
    }, [queue]);
    const change = (order: Order) => onChange({ ...shop, orders: shop.orders.map((o) => (o.no === order.no ? order : o)) });
    const sought = query.trim().toLowerCase();
    const found = shop.orders.filter((o) => queuesOf(o).includes(queue) && (String(o.no).startsWith(sought) || o.name.toLowerCase().includes(sought)));
    const groups = [
        ...stepsOf(shop, queue).map((step, at) => ({ ...step, at, orders: found.filter((o) => inStep(o, queue, step.id).length > 0).reverse() })),
        { id: 'released', name: 'Released', at: 9, orders: found.filter((o) => left(o, queue).length === 0) },
    ].filter((g) => g.orders.length > 0);
    const list = groups.length === 0 ? (
        <Empty>{sought ? 'No order has that number or name.' : `Nothing is waiting in ${queueName(shop, queue)}.`}</Empty>
    ) : (
        <div className="grid grid-cols-[repeat(auto-fit,minmax(min(17rem,100%),1fr))] items-start gap-x-5 gap-y-8">
            {groups.map((g) => (
                <section key={g.id} aria-labelledby={`step-${g.id}`} className="flex flex-col gap-3">
                    <h2 id={`step-${g.id}`} className="flex items-center gap-3 text-xl leading-tight font-bold tracking-[-.03em]">
                        <StepSign queue={g.id === 'released' ? LAUNDRY : queue} id={g.id} at={g.at} />
                        <span className="wrap-anywhere">{g.name} <span className="text-muted-foreground tabular-nums">{g.orders.length}</span></span>
                    </h2>
                    <ul className="flex flex-col gap-2">
                        {g.orders.map((o) => (
                            <li key={o.no}><Row shop={shop} order={o} queue={queue} step={g.id} onChange={change} onOpen={(asks) => setOpen({ no: o.no, asks })} /></li>
                        ))}
                    </ul>
                </section>
            ))}
        </div>
    );
    const order = open && shop.orders.find((o) => o.no === open.no);

    return (
        <>
            <Field id="find" type="search" label="Order number or name" className="max-w-sm" value={query} onChange={(e) => setQuery(e.target.value)} />
            {all.length > 1 ? (
                <Tabs value={queue} onValueChange={setChosen} className="min-w-0 gap-7">
                    <div ref={strip} className="max-w-full self-start overflow-x-auto rounded-full [scrollbar-width:none] phone:self-stretch">
                        <TabsList aria-label="Queue" className="w-max phone:min-w-full">
                            {all.map((id) => (
                                <TabsTrigger key={id} value={id} aria-label={`${queueName(shop, id)}, ${waiting(shop, id).length}`} className="max-w-44">
                                    <span className="truncate">{queueName(shop, id)}</span>
                                    <span className="tabular-nums">{waiting(shop, id).length}</span>
                                </TabsTrigger>
                            ))}
                        </TabsList>
                    </div>
                    <TabsContent value={queue}>{list}</TabsContent>
                </Tabs>
            ) : list}
            {order && <OrderSheet shop={shop} order={order} asks={open.asks} onChange={change} onClose={() => setOpen(undefined)} />}
        </>
    );
}

/** An order in one step: what of it is there, and the button that takes that on. */
function Row({ shop, order, queue, step, onChange, onOpen }: { shop: Shop; order: Order; queue: string; step: string; onChange: (order: Order) => void; onOpen: (asks?: Asks) => void }) {
    const all = order.things.filter((t) => t.in === queue);
    const inside = left(order, queue);
    const here = inside.length > 0 ? inStep(order, queue, step) : all;
    const out = all.length - inside.length;
    const next = nextMark(shop, queue, step);
    const last = here[0].marks.at(-1);
    const elsewhere = queuesOf(order).filter((q) => q !== queue && left(order, q).length === 0);
    const item = shop.items.find((i) => i.id === here[0]?.item);
    const allReady = left(order).every(isReady);
    const go = () => {
        if (next) {
            return here.length > 1 ? onOpen({ queue, step }) : onChange(stepOn(shop, order, keysOf(here)));
        }

        return allReady && !order.owed ? onChange(release(order, keysOf(left(order)))) : onOpen('release');
    };

    return (
        <div className="overflow-hidden rounded-[10px] bg-[#1c1c1c]">
            <Button variant="secondary" className="h-auto w-full justify-start gap-3 rounded-[10px] bg-transparent px-4 py-3 text-left font-normal whitespace-normal hover:bg-[#262626]" onClick={() => onOpen()}>
                <span className="min-w-12 shrink-0 text-4xl leading-none font-bold tracking-[-.04em] tabular-nums">{order.no}</span>
                <span className="flex min-w-0 flex-1 flex-col items-start gap-0.5">
                    <span className="text-base font-semibold wrap-anywhere">{order.name}</span>
                    <span className="text-sm wrap-anywhere">{queue === LAUNDRY ? `${here.length} ${here.length > 1 ? 'loads' : 'load'}` : someNames(here, all)}</span>
                    {here.some((t) => t.with && t.item) && <span className="text-sm font-semibold wrap-anywhere">{here.find((t) => t.with)!.with}</span>}
                    {last && inside.length > 0 && <span className="text-sm text-muted-foreground">Since {last.when}</span>}
                    {inside.length === 0 && <span className="text-sm text-muted-foreground">{order.releases.at(-1)!.when}, by {order.releases.at(-1)!.by}</span>}
                    {out > 0 && inside.length > 0 && <Badge variant="outline">{out} of {all.length} released</Badge>}
                    {elsewhere.map((q) => <Badge key={q} variant="outline" className="max-w-full whitespace-normal">{queueName(shop, q)} released</Badge>)}
                    {order.owed && <Badge variant="outline" className="max-w-full px-2 whitespace-normal text-warning">Not paid {order.owed}</Badge>}
                </span>
                {item && <ItemPicture of={item} size={52} />}
            </Button>
            {inside.length > 0 && queue !== LAUNDRY && (
                <div className="px-4 pb-3">
                    <Button size="sm" aria-label={`${next?.text ?? 'Release'}, order ${order.no}`} onClick={go}>
                        {next?.text ?? 'Release'}
                    </Button>
                </div>
            )}
        </div>
    );
}

/** The order with these things out. */
export function release(order: Order, keys: string[], reason?: string): Order {
    const id = Math.max(0, ...order.releases.map((r) => r.id)) + 1;

    return {
        ...order,
        releases: [...order.releases, { id, when: '2:05 PM', by: 'Liza', reason }],
        things: order.things.map((t) => (keys.includes(t.key) ? { ...t, release: id } : t)),
    };
}
