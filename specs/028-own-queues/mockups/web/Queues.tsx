import { useState } from 'react';
import { AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle } from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Item, ItemActions, ItemContent, ItemDescription, ItemTitle } from '@/components/ui/item';
import QueueForm from './QueueForm';
import { useMove } from './parts';
import { LAUNDRY, READY, inStep, stepsOf, waiting } from './shop';
import type { Queue, Shop } from './shop';

type Props = { shop: Shop; onChange: (shop: Shop) => void; onGo: (page: string) => void };

/** Setup: the queues in the order of their tabs. */
export default function Queues({ shop, onChange, onGo }: Props) {
    const [open, setOpen] = useState<{ form: Queue | null } | { remove: Queue }>();
    const { buttons, heard } = useMove(shop.queues, (q) => q.id, (q) => q.name, (queues) => onChange({ ...shop, queues }));
    const close = () => setOpen(undefined);
    const save = (queue: Queue) => {
        const old = shop.queues.find((q) => q.id === queue.id);
        const kept = new Set([...queue.steps.map((s) => s.id), READY.id]);
        const before = (at: string) => {
            const passed = old!.steps.slice(0, old!.steps.findIndex((s) => s.id === at));

            return passed.filter((s) => kept.has(s.id)).at(-1)!.id;
        };
        onChange({
            ...shop,
            queues: old ? shop.queues.map((q) => (q === old ? queue : q)) : [...shop.queues, queue],
            orders: shop.orders.map((o) => ({
                ...o,
                things: o.things.map((t) => (t.in === queue.id && !kept.has(t.at) ? { ...t, at: before(t.at) } : t)),
            })),
        });
        close();
    };

    return (
        <>
            <Button data-add className="self-start" onClick={() => setOpen({ form: null })}>Add queue</Button>
            {heard}
            <ul aria-label="Queues" className="flex flex-col gap-2">
                <li>
                    <Row shop={shop} id={LAUNDRY} name="Laundry" about="Always there. Its steps follow the machines." />
                </li>
                {shop.queues.map((q, i) => {
                    const names = shop.items.filter((s) => s.queue === q.id).map((s) => s.name);

                    return (
                        <li key={q.id}>
                            <Row shop={shop} id={q.id} name={q.name} about={names.join(', ') || 'No services yet. Choose it for a service under Prices.'}>
                                {buttons(i)}
                                <Button variant="outline" aria-label={`Edit ${q.name}`} onClick={() => setOpen({ form: q })}>Edit</Button>
                                <Button variant="outline" aria-label={`Remove ${q.name}`} onClick={() => setOpen({ remove: q })}>Remove</Button>
                            </Row>
                        </li>
                    );
                })}
            </ul>
            {open && 'form' in open && (
                <QueueForm
                    queue={open.form ?? undefined}
                    taken={['Laundry', ...shop.queues.filter((q) => q !== open.form).map((q) => q.name)]}
                    ordersIn={(step) => shop.orders.filter((o) => open.form && inStep(o, open.form.id, step).length > 0).length}
                    onSave={save}
                    onClose={close}
                />
            )}
            {open && 'remove' in open && (
                <RemoveQueue
                    shop={shop}
                    queue={open.remove}
                    onGo={onGo}
                    onClose={close}
                    onRemove={() => {
                        onChange({ ...shop, queues: shop.queues.filter((q) => q !== open.remove) });
                        close();
                    }}
                />
            )}
        </>
    );
}

function Row({ shop, id, name, about, children }: { shop: Shop; id: string; name: string; about: string; children?: React.ReactNode }) {
    return (
        <Item className="gap-x-6 gap-y-3 bg-[#1c1c1c] phone:p-3.5">
            <ItemContent className="min-w-60 gap-1.5">
                <ItemTitle className="text-lg leading-tight font-bold">{name}</ItemTitle>
                <ol aria-label={`Steps of ${name}`} className="flex flex-wrap gap-x-1.5 gap-y-0.5 text-base">
                    {[...stepsOf(shop, id), { id: 'released', name: 'Released' }].map((s, i) => (
                        <li key={s.id} className={i === 0 ? '' : 'before:mr-1.5 before:text-muted-foreground before:content-["→"]'}>{s.name}</li>
                    ))}
                </ol>
                <ItemDescription className="line-clamp-none">{about}</ItemDescription>
            </ItemContent>
            {children && <ItemActions className="phone:w-full">{children}</ItemActions>}
        </Item>
    );
}

function RemoveQueue({ shop, queue, onGo, onRemove, onClose }: Pick<Props, 'shop' | 'onGo'> & { queue: Queue; onRemove: () => void; onClose: () => void }) {
    const services = shop.items.filter((i) => i.queue === queue.id).map((i) => i.name);
    const orders = waiting(shop, queue.id).length;
    const needed = services.length > 0 || orders > 0;

    return (
        <AlertDialog open onOpenChange={onClose}>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{needed ? `${queue.name} is still used` : `Remove ${queue.name}?`}</AlertDialogTitle>
                    <AlertDialogDescription>
                        {services.length > 0 && `${services.join(', ')} ${services.length > 1 ? 'go' : 'goes'} to this queue. Choose another one under Prices first. `}
                        {orders > 0 && `${orders} ${orders > 1 ? 'orders are' : 'order is'} in it. Release ${orders > 1 ? 'them' : 'it'} first.`}
                        {!needed && 'Its old orders stay as they are.'}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{needed ? 'Close' : 'Keep it'}</AlertDialogCancel>
                    {services.length > 0 && <AlertDialogAction onClick={() => onGo('Prices')}>Open Prices</AlertDialogAction>}
                    {orders > 0 && <AlertDialogAction onClick={() => onGo(`Queue/${queue.id}`)}>Open Queue</AlertDialogAction>}
                    {!needed && <AlertDialogAction variant="destructive" onClick={onRemove}>Remove</AlertDialogAction>}
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
