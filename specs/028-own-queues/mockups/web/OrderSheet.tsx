import { useState } from 'react';
import FormOverlay from '@/components/FormOverlay';
import { OverlayBody, OverlayDone, OverlayFooter } from '@/components/OverlayForm';
import ReasonForm from '@/components/ReasonForm';
import SheetView from '@/components/SheetView';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { cn } from '@/lib/utils';
import { ItemPicture } from './Prices';
import { release } from './QueuePage';
import { LAUNDRY, isReady, left, nextMark, queueName, stepName, stepsOf, thingName } from './shop';
import type { Order, Part, Shop, Thing } from './shop';

export type Asks = 'release' | 'some';
type Props = { shop: Shop; order: Order; asks?: Asks; onChange: (order: Order) => void; onClose: () => void };
type View = { ask: 'pay' | 'free'; next: Asks } | { ask: 'list'; ticked: string[] } | { ask: 'why'; keys: string[]; back?: string[] };

export function stepOn(shop: Shop, order: Order, part: Part): Order {
    const { to } = nextMark(shop, part)!;

    return { ...order, parts: order.parts.map((p) => (p === part ? { ...p, at: to.id, marks: [...p.marks, { step: to.name, when: '2:05 PM', by: 'Liza' }] } : p)) };
}

function stepBack(shop: Shop, order: Order, part: Part): Order {
    const all = stepsOf(shop, part.in);
    const before = all[all.findIndex((s) => s.id === part.at) - 1];

    return { ...order, parts: order.parts.map((p) => (p === part ? { ...p, at: before.id, marks: p.marks.slice(0, -1) } : p)) };
}

export default function OrderSheet({ onClose, ...of }: Props) {
    return (
        <FormOverlay title={`Order ${of.order.no}`} onClose={onClose}>
            <Inside {...of} />
        </FormOverlay>
    );
}

function Inside({ shop, order, asks, onChange }: Omit<Props, 'onClose'>) {
    const inside = left(order);
    const ready = inside.filter((t) => isReady(order, t));
    const keysOf = (things: Thing[]) => things.map((t) => t.key);

    /** What Release and Release some open; without a view it is released at once. */
    const viewOf = (which: Asks, paid = !order.owed): View | undefined => {
        if (!paid) {
            return { ask: 'pay', next: which };
        }

        if (which === 'some' || (inside.length > 1 && ready.length < inside.length)) {
            return { ask: 'list', ticked: keysOf(which === 'some' ? [] : ready.length > 0 ? ready : inside) };
        }

        return ready.length < inside.length ? { ask: 'why', keys: keysOf(inside) } : undefined;
    };
    const [view, setView] = useState<View | undefined>(() => asks && viewOf(asks));
    const [reason, setReason] = useState<string>();
    const back = () => setView(undefined);
    const out = (keys: string[], why = reason) => {
        onChange(release(order, keys, why));
        setReason(undefined);
        back();
    };
    const ask = (which: Asks, paid?: boolean) => {
        const next = viewOf(which, paid);
        setView(next);

        return next;
    };
    const go = (keys: string[], ticked?: string[]) =>
        keys.every((k) => ready.some((t) => t.key === k)) ? out(keys) : setView({ ask: 'why', keys, back: ticked });

    if (view?.ask === 'pay') {
        return (
            <OverlayBody>
                <SheetView title={`Not paid ${order.owed}`}>
                    <p>The whole order is paid first. Then you choose what goes home.</p>
                    <div className="flex flex-wrap gap-2">
                        <Button
                            onClick={() => {
                                const paid = { ...order, owed: undefined };
                                onChange(ask(view.next, true) ? paid : release(paid, keysOf(inside)));
                            }}
                        >
                            Take payment
                        </Button>
                        <Button variant="outline" onClick={() => setView({ ...view, ask: 'free' })}>Release without payment</Button>
                        <Button variant="outline" onClick={back}>Back</Button>
                    </div>
                </SheetView>
            </OverlayBody>
        );
    }

    if (view?.ask === 'free') {
        return (
            <OverlayBody>
                <SheetView title={`Not paid ${order.owed}.`}>
                    <ReasonForm
                        label="Why is it released now?"
                        save="Release without payment"
                        disabled={false}
                        onSave={(why) => {
                            setReason(why);

                            if (!ask(view.next, true)) {
                                out(keysOf(inside), why);
                            }
                        }}
                    >
                        <Button type="button" variant="outline" onClick={back}>Back</Button>
                    </ReasonForm>
                </SheetView>
            </OverlayBody>
        );
    }

    if (view?.ask === 'why') {
        const names = inside.filter((t) => view.keys.includes(t.key) && !isReady(order, t)).map((t) => `${thingName(t)} (${stepName(shop, order, t.in)})`);

        return (
            <OverlayBody>
                <SheetView title={`Not ready: ${names.join(', ')}`}>
                    <ReasonForm label="Why is it released now?" save="Release anyway" disabled={false} onSave={(why) => out(view.keys, why)}>
                        <Button type="button" variant="outline" onClick={() => setView(view.back && { ask: 'list', ticked: view.back })}>Back</Button>
                    </ReasonForm>
                </SheetView>
            </OverlayBody>
        );
    }

    if (view?.ask === 'list') {
        return (
            <ReleaseList
                shop={shop}
                order={order}
                ticked={view.ticked}
                onTick={(ticked) => setView({ ask: 'list', ticked })}
                onRelease={() => go(view.ticked, view.ticked)}
                onBack={back}
            />
        );
    }

    return (
        <>
            <OverlayBody>
                <div className="flex items-center gap-4">
                    <p aria-hidden="true" className="text-6xl leading-none font-bold tracking-[-.05em] tabular-nums">{order.no}</p>
                    <div className="flex min-w-0 flex-1 flex-col items-start gap-1">
                        <p className="text-lg leading-tight font-bold wrap-anywhere">{order.name}</p>
                        {order.owed && <p className="font-semibold text-warning">Not paid {order.owed}</p>}
                    </div>
                </div>
                {order.parts.map((part) => <PartSteps key={part.in} shop={shop} order={order} part={part} onChange={onChange} />)}
                {order.releases.length > 0 && (
                    <section aria-labelledby="releases" className="flex flex-col gap-2">
                        <h3 id="releases" className="font-bold">Released</h3>
                        <ul className="flex flex-col">
                            {order.releases.map((r) => (
                                <li key={r.id} className="flex items-center gap-3 border-t py-2.5">
                                    <span className="min-w-0 flex-1">
                                        <span className="block font-semibold wrap-anywhere">{order.things.filter((t) => t.release === r.id).map(thingName).join(', ')}</span>
                                        <span className="block text-sm text-muted-foreground">Today, {r.when}, by {r.by}{r.reason && `: ${r.reason}`}</span>
                                    </span>
                                    <Button
                                        size="sm"
                                        variant="outline"
                                        onClick={() => onChange({ ...order, releases: order.releases.filter((o) => o !== r), things: order.things.map((t) => (t.release === r.id ? { ...t, release: undefined } : t)) })}
                                    >
                                        Not released
                                    </Button>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
            </OverlayBody>
            <OverlayDone label="Close">
                {inside.length > 0 && <Button onClick={() => ask('release') ?? out(keysOf(inside))}>Release</Button>}
                {inside.length > 1 && <Button variant="outline" onClick={() => ask('some')}>Release some</Button>}
            </OverlayDone>
        </>
    );
}

/** What an order has in one queue: its things, how far they are, and the next step. */
function PartSteps({ shop, order, part, onChange }: { shop: Shop; order: Order; part: Part; onChange: (order: Order) => void }) {
    const things = order.things.filter((t) => t.in === part.in);
    const over = left(order, part.in).length === 0;
    const steps = [...stepsOf(shop, part.in), { id: 'released', name: 'Released' }];
    const at = over ? steps.length - 1 : steps.findIndex((s) => s.id === part.at);
    const next = nextMark(shop, part);
    const last = part.marks.at(-1);
    const id = `part-${part.in}`;

    return (
        <section aria-labelledby={id} className="flex flex-col gap-3">
            <h3 id={id} className="font-bold wrap-anywhere">{queueName(shop, part.in)}</h3>
            <ul className="flex flex-col gap-2">
                {things.map((t) => (
                    <li key={t.key} className={cn('flex items-center gap-3', t.release && 'text-muted-foreground')}>
                        <Photo shop={shop} thing={t} size={44} />
                        <span className="min-w-0 flex-1">
                            <span className="block font-semibold wrap-anywhere">{thingName(t)}</span>
                            {t.with && <span className="block text-sm">{t.with}</span>}
                        </span>
                        {t.release && <span className="text-sm">Released {order.releases.find((r) => r.id === t.release)?.when}</span>}
                    </li>
                ))}
            </ul>
            <ol aria-label={`Steps of ${queueName(shop, part.in)}`} className="grid gap-1.5 text-sm" style={{ gridTemplateColumns: `repeat(${steps.length}, minmax(0, 1fr))` }}>
                {steps.map((s, i) => (
                    <li key={s.id} aria-current={i === at ? 'step' : undefined} className={cn('border-t-4 pt-1.5', i === at ? 'border-primary font-bold' : 'text-muted-foreground', steps.length > 5 && i !== at && 'max-sm:*:sr-only')}>
                        <span className={i === at && steps.length > 5 ? 'max-sm:whitespace-nowrap' : 'wrap-anywhere'}>{s.name}</span>
                    </li>
                ))}
            </ol>
            {last && <p className="text-sm text-muted-foreground">{last.step} since {last.when}, by {last.by}</p>}
            {!over && (next || last) && (
                <div className="flex flex-wrap gap-2">
                    {next && <Button size="sm" onClick={() => onChange(stepOn(shop, order, part))}>{next.text}</Button>}
                    {last && <Button size="sm" variant="outline" onClick={() => onChange(stepBack(shop, order, part))}>Undo {last.step}</Button>}
                </div>
            )}
        </section>
    );
}

function Photo({ shop, thing, size }: { shop: Shop; thing: Thing; size: number }) {
    const item = shop.items.find((i) => i.id === (thing.in === LAUNDRY ? 'wash' : thing.item));

    return item && <ItemPicture of={item} size={size} />;
}

/** What is left of the order, by queue, to tick what goes home now. */
function ReleaseList({ shop, order, ticked, onTick, onRelease, onBack }: { shop: Shop; order: Order; ticked: string[]; onTick: (keys: string[]) => void; onRelease: () => void; onBack: () => void }) {
    const inside = left(order);
    const turn = (keys: string[], on: boolean) => onTick(inside.map((t) => t.key).filter((k) => (keys.includes(k) ? on : ticked.includes(k))));

    return (
        <>
            <OverlayBody>
                <SheetView title="What goes home now?">
                    {order.parts.filter((p) => left(order, p.in).length > 0).map((part) => {
                        const things = left(order, part.in);
                        const keys = things.map((t) => t.key);
                        const on = keys.filter((k) => ticked.includes(k)).length;

                        return (
                            <fieldset key={part.in} className="flex flex-col">
                                <legend className="sr-only">{queueName(shop, part.in)}</legend>
                                <label className="flex min-h-12 cursor-pointer items-center gap-3 border-b font-bold">
                                    <Checkbox aria-label={`All of ${queueName(shop, part.in)}`} checked={on === keys.length ? true : on > 0 ? 'indeterminate' : false} onCheckedChange={(to) => turn(keys, to === true)} />
                                    <span className="wrap-anywhere">{queueName(shop, part.in)}</span>
                                </label>
                                {things.map((t) => (
                                    <label key={t.key} className="flex min-h-15 cursor-pointer items-center gap-3 py-1.5 pl-6">
                                        <Checkbox checked={ticked.includes(t.key)} onCheckedChange={(to) => turn([t.key], to === true)} />
                                        <Photo shop={shop} thing={t} size={44} />
                                        <span className="min-w-0 flex-1">
                                            <span className="block font-semibold wrap-anywhere">{thingName(t)}</span>
                                            {t.with && <span className="block text-sm text-muted-foreground">{t.with}</span>}
                                        </span>
                                        <span className={cn('text-sm', isReady(order, t) ? 'font-semibold text-primary' : 'text-muted-foreground')}>{stepName(shop, order, t.in)}</span>
                                    </label>
                                ))}
                            </fieldset>
                        );
                    })}
                </SheetView>
            </OverlayBody>
            <OverlayFooter>
                <Button disabled={ticked.length === 0} onClick={onRelease}>{ticked.length === inside.length ? 'Release all' : ticked.length === 0 ? 'Release' : `Release ${ticked.length} of ${inside.length}`}</Button>
                <Button variant="outline" onClick={onBack}>Back</Button>
            </OverlayFooter>
        </>
    );
}
