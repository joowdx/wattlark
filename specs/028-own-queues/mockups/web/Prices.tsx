import { useRef, useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import Named from '@/components/Named';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useKept, useOverlay } from '@/hooks/useOverlay';
import { ITEM_KINDS } from '@/lib/labels';
import { ThingPicture } from '../../../024-add-ons/mockups/web/data';
import { Note, useMove } from './parts';
import { KINDS, queueName } from './shop';
import type { Item, Shop, SoldKind } from './shop';

type Props = { shop: Shop; onChange: (shop: Shop) => void };
export const ItemPicture = ({ of, size }: { of: Item; size: number }) => <ThingPicture of={of as never} size={size} />;

/** Setup: the price list in the order of Sale, and each service with its queue. */
export default function Prices({ shop, onChange }: Props) {
    const [open, setOpen] = useState<Item | 'order'>();
    const close = () => setOpen(undefined);
    const rows = shop.kinds.flatMap((kind) => shop.items.filter((i) => i.kind === kind));

    return (
        <>
            <div className="flex gap-3">
                <Button data-add onClick={() => setOpen(shop.items.find((i) => i.id === 'fold'))}>Add item</Button>
                <Button variant="outline" onClick={() => setOpen('order')}>Order</Button>
            </div>
            <Table aria-label="Prices">
                <TableHeader>
                    <TableRow>
                        <TableHead>Item</TableHead>
                        <TableHead className="phone:hidden">Kind</TableHead>
                        <TableHead className="text-right phone:hidden">Price</TableHead>
                        <TableHead><span className="sr-only">Actions</span></TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {rows.map((item) => (
                        <TableRow key={item.id}>
                            <TableCell className="rounded-l-md whitespace-normal">
                                <Named
                                    picture={<ItemPicture of={item} size={42} />}
                                    notes={<>
                                        <span className="hidden phone:block">{item.price}</span>
                                        {item.queue && <span>Queue: {queueName(shop, item.queue)}</span>}
                                    </>}
                                >
                                    <span className="flex flex-wrap items-center gap-2">
                                        {item.name}
                                        {item.addOn && <Badge variant="outline">Add-on</Badge>}
                                    </span>
                                </Named>
                            </TableCell>
                            <TableCell className="phone:hidden">{ITEM_KINDS[item.kind]}</TableCell>
                            <TableCell className="text-right phone:hidden">{item.price}</TableCell>
                            <TableCell className="rounded-r-md text-right">
                                <Button variant="outline" aria-label={`Edit ${item.name}`} onClick={() => setOpen(item)}>Edit</Button>
                            </TableCell>
                        </TableRow>
                    ))}
                </TableBody>
            </Table>
            {open === 'order' && (
                <FormOverlay title="Order on Sale" onClose={close}>
                    <KindOrder kinds={shop.kinds} onSave={(kinds) => { onChange({ ...shop, kinds }); close(); }} />
                </FormOverlay>
            )}
            {open && open !== 'order' && (
                <FormOverlay title={`Edit ${open.name}`} onClose={close}>
                    <ItemFields
                        shop={shop}
                        item={open}
                        onSave={(queue) => {
                            onChange({ ...shop, items: shop.items.map((i) => (i.id === open.id ? { ...i, queue: queue || undefined } : i)) });
                            close();
                        }}
                    />
                </FormOverlay>
            )}
        </>
    );
}

function KindOrder({ kinds: saved, onSave }: { kinds: SoldKind[]; onSave: (kinds: SoldKind[]) => void }) {
    const { close, leave } = useOverlay();
    const form = useRef<HTMLFormElement>(null);
    const [kinds, setKinds] = useState(saved);
    const { buttons, heard } = useMove(kinds, (k) => k, (k) => KINDS[k], setKinds);
    useKept(() => form.current!);

    return (
        <form ref={form} className="flex min-h-0 flex-col" onSubmit={(e) => { e.preventDefault(); onSave(kinds); }}>
            <OverlayBody>
                <p>The order of the buttons and the items on Sale and at the Counter.</p>
                {heard}
                <ol className="flex flex-col">
                    {kinds.map((kind, i) => (
                        <li key={kind} className="flex min-h-14 items-center gap-2 border-b last:border-b-0">
                            <input type="hidden" name="kinds" value={kind} />
                            <span className="flex-1 font-semibold">{KINDS[kind]}</span>
                            {buttons(i)}
                        </li>
                    ))}
                </ol>
            </OverlayBody>
            <OverlayFooter>
                <Button type="submit">Save</Button>
                <Button type="button" variant="outline" onClick={() => leave(close)}>Cancel</Button>
            </OverlayFooter>
        </form>
    );
}

function ItemFields({ shop, item, onSave }: { shop: Shop; item: Item; onSave: (queue: string) => void }) {
    const { leave } = useOverlay();
    const form = useRef<HTMLFormElement>(null);
    const [queue, setQueue] = useState(item.queue ?? '');
    useKept(() => form.current!);
    const hint = queue ? 'Each sale of it is in this queue until it is released.' : 'It is sold and does not go to the Queue.';

    return (
        <form ref={form} className="flex min-h-0 flex-col" onSubmit={(e) => { e.preventDefault(); onSave(queue); }}>
            <OverlayBody>
                <Field id="name" name="name" label="Name" defaultValue={item.name} />
                {item.kind === 'service' ? (
                    <Field id="queue" label="Queue" hint={`${hint}${item.variants ? ' One for all of its variants.' : ''}`}>
                        <Choice id="queue" name="queue" aria-describedby="queue-hint" value={queue} onValueChange={setQueue} options={[{ value: '', label: 'None' }, ...shop.queues.map((q) => ({ value: q.id, label: q.name }))]} />
                    </Field>
                ) : (
                    <Note>only a service has a Queue.</Note>
                )}
                <Note>the other fields stay as they are. Track in Queue is gone.</Note>
            </OverlayBody>
            <OverlayFooter>
                <Button type="submit">Save</Button>
                <Button type="button" variant="outline" onClick={() => leave()}>Cancel</Button>
            </OverlayFooter>
        </form>
    );
}
