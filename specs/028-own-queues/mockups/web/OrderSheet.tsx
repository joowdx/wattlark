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
import { LAUNDRY, READY, inStep, isReady, keysOf, left, nextMark, queueName, queuesOf, stepBack, stepName, stepOn, stepsOf, thingName } from './shop';
import type { Order, Shop, Thing } from './shop';

type Out = 'release' | 'some';
/** What the sheet opens with: a release, or which things of a step go on. */
export type Asks = Out | { queue: string; step: string };
type Props = { shop: Shop; order: Order; asks?: Asks; onChange: (order: Order) => void; onClose: () => void };
type View = { ask: 'pay' | 'free'; next: Out } | { ask: 'list'; ticked: string[] } | { ask: 'why'; keys: string[]; back?: string[] };

export default function OrderSheet({ onClose, ...of }: Props) {
    return (
        <FormOverlay title={`Order ${of.order.no}`} onClose={onClose}>
            {typeof of.asks === 'object' ? (
                <WhichOne {...of} {...of.asks} onClose={onClose} />
            ) : (
                <Inside {...of} asks={of.asks} />
            )}
        </FormOverlay>
    );
}

function Inside({ shop, order, asks, onChange }: Omit<Props, 'onClose' | 'asks'> & { asks?: Out }) {
    const inside = left(order);
    const ready = inside.filter(isReady);

    /** What Release and Release some open; without a view it is released at once. */
    const viewOf = (which: Out, paid = !order.owed): View | undefined => {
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
    const ask = (which: Out, paid?: boolean) => {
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
        const names = inside.filter((t) => view.keys.includes(t.key) && !isReady(t)).map((t) => `${thingName(t)} (${stepName(shop, t)})`);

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
                {queuesOf(order).map((q) => <PartSteps key={q} shop={shop} order={order} queue={q} onChange={onChange} />)}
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

/** The things of an order that are in one step: a tap takes that one on. */
function WhichOne({ shop, order, queue, step, onChange, onClose }: Props & { queue: string; step: string }) {
    const here = inStep(order, queue, step);
    const { to } = nextMark(shop, queue, step)!;
    const go = (things: Thing[]) => {
        onChange(stepOn(shop, order, keysOf(things)));
        onClose();
    };

    return (
        <>
            <OverlayBody>
                <SheetView title={to === READY ? 'Which one is ready?' : `Which one goes to ${to.name}?`}>
                    <ul className="flex flex-col gap-2">
                        {here.map((t) => (
                            <li key={t.key}>
                                <Button variant="secondary" className="h-auto min-h-16 w-full justify-start gap-3 rounded-[10px] px-3 py-2 text-left whitespace-normal" onClick={() => go([t])}>
                                    <Photo shop={shop} thing={t} size={48} />
                                    <span className="min-w-0 flex-1">
                                        <span className="block font-semibold wrap-anywhere">{thingName(t)}</span>
                                        {t.with && <span className="block text-sm font-normal text-muted-foreground">{t.with}</span>}
                                    </span>
                                </Button>
                            </li>
                        ))}
                    </ul>
                </SheetView>
            </OverlayBody>
            <OverlayFooter>
                <Button onClick={() => go(here)}>All {here.length}</Button>
                <Button variant="outline" onClick={onClose}>Back</Button>
            </OverlayFooter>
        </>
    );
}

/** What an order has in one queue: how far its things are, and the next step of each. Loads go together. */
function PartSteps({ shop, order, queue, onChange }: { shop: Shop; order: Order; queue: string; onChange: (order: Order) => void }) {
    const things = order.things.filter((t) => t.in === queue);
    const inside = left(order, queue);
    const steps = [...stepsOf(shop, queue), { id: 'released', name: 'Released' }];
    const count = (id: string) => things.filter((t) => (t.release ? 'released' : t.at) === id).length;
    const id = `part-${queue}`;
    const buttons = (of: Thing[], name?: string) => {
        const next = nextMark(shop, queue, of[0].at);
        const last = of[0].marks.at(-1);
        const about = name && `, ${name}`;

        return (next || last) && (
            <div className="flex flex-wrap gap-2">
                {next && <Button size="sm" aria-label={about && next.text + about} onClick={() => onChange(stepOn(shop, order, keysOf(of)))}>{next.text}</Button>}
                {last && <Button size="sm" variant="outline" aria-label={about && `Undo ${last.step}${about}`} onClick={() => onChange(stepBack(shop, order, keysOf(of)))}>Undo {last.step}</Button>}
            </div>
        );
    };
    const since = (t: Thing) => {
        const release = order.releases.find((r) => r.id === t.release);
        const last = t.marks.at(-1);

        return release ? `Released ${release.when}, by ${release.by}` : last ? `${last.step} since ${last.when}, by ${last.by}` : stepName(shop, t);
    };

    return (
        <section aria-labelledby={id} className="flex flex-col gap-3">
            <h3 id={id} className="font-bold wrap-anywhere">{queueName(shop, queue)}</h3>
            <ol aria-label={`Steps of ${queueName(shop, queue)}`} className="grid gap-1.5 text-sm" style={{ gridTemplateColumns: `repeat(${steps.length}, minmax(0, 1fr))` }}>
                {steps.map((s) => {
                    const here = count(s.id);

                    return (
                        <li key={s.id} aria-current={here > 0 ? 'step' : undefined} className={cn('border-t-4 pt-1.5', here > 0 ? 'border-primary font-bold' : 'text-muted-foreground', steps.length > 5 && here === 0 && 'max-sm:*:sr-only')}>
                            <span className={here > 0 && steps.length > 5 ? 'max-sm:whitespace-nowrap' : 'wrap-anywhere'}>{s.name}{here > 0 && things.length > 1 && <span className={steps.length > 5 ? 'max-sm:inline sm:block' : 'block'}> {here}</span>}</span>
                        </li>
                    );
                })}
            </ol>
            <ul className="flex flex-col gap-4">
                {things.map((t) => (
                    <li key={t.key} className={cn('flex items-start gap-3', t.release && 'text-muted-foreground')}>
                        <Photo shop={shop} thing={t} size={44} />
                        <div className="flex min-w-0 flex-1 flex-col gap-2">
                            <div>
                                <p className="font-semibold wrap-anywhere">{thingName(t)}</p>
                                {t.with && <p className="text-sm">{t.with}</p>}
                                <p className="text-sm text-muted-foreground">{since(t)}</p>
                            </div>
                            {!t.release && queue !== LAUNDRY && buttons([t], thingName(t))}
                        </div>
                    </li>
                ))}
            </ul>
            {queue === LAUNDRY && inside.length > 0 && buttons(inside)}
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
                    {queuesOf(order).filter((q) => left(order, q).length > 0).map((queue) => {
                        const things = left(order, queue);
                        const keys = keysOf(things);
                        const on = keys.filter((k) => ticked.includes(k)).length;

                        return (
                            <fieldset key={queue} className="flex flex-col">
                                <legend className="sr-only">{queueName(shop, queue)}</legend>
                                <label className="flex min-h-12 cursor-pointer items-center gap-3 border-b font-bold">
                                    <Checkbox aria-label={`All of ${queueName(shop, queue)}`} checked={on === keys.length ? true : on > 0 ? 'indeterminate' : false} onCheckedChange={(to) => turn(keys, to === true)} />
                                    <span className="wrap-anywhere">{queueName(shop, queue)}</span>
                                </label>
                                {things.map((t) => (
                                    <label key={t.key} className="flex min-h-15 cursor-pointer items-center gap-3 py-1.5 pl-6">
                                        <Checkbox checked={ticked.includes(t.key)} onCheckedChange={(to) => turn([t.key], to === true)} />
                                        <Photo shop={shop} thing={t} size={44} />
                                        <span className="min-w-0 flex-1">
                                            <span className="block font-semibold wrap-anywhere">{thingName(t)}</span>
                                            {t.with && <span className="block text-sm text-muted-foreground">{t.with}</span>}
                                        </span>
                                        <span className={cn('text-sm', isReady(t) ? 'font-semibold text-primary' : 'text-muted-foreground')}>{stepName(shop, t)}</span>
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
