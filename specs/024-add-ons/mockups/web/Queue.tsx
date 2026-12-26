import { Camera, Plus } from 'lucide-react';
import { useId, useState } from 'react';
import FormOverlay from '@/components/FormOverlay';
import { OverlayBody, OverlayDone, OverlayFooter } from '@/components/OverlayForm';
import PaymentChoice, { CASH, LATER } from '@/components/PaymentChoice';
import StageSign from '@/components/StageSign';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { stageText } from '@/lib/queue';
import { cn } from '@/lib/utils';
import type { Stage } from '@/types';
import { ThingPicture, costOf, pesos, priceWith, thing } from './data';
import { AddOnPicking } from './Picking';
import type { Extras } from './Picking';

type Bought = { of: string; values: string[]; ones: Extras[] };
type Order = { number: number; name: string; stage: Stage; status: string; bought: Bought[]; owed: number };
type Adding = { line: number; at: number | 'all'; ones: Extras[] };
type View = { what: 'order' } | { what: 'take' } | ({ what: 'pick' | 'pay' } & Adding);

const STAGES: Stage[] = ['to_do', 'in_progress', 'ready'];
const TRACK: Stage[] = [...STAGES, 'released'];
const NEXT: Partial<Record<Stage, string>> = { to_do: 'Start', in_progress: 'Done', ready: 'Release' };
// Without an account, so that no payment code is drawn.
const METHODS = [{ id: 'gcash', version_id: 'gcash', name: 'GCash', asks_reference: false, number: null, code: null }];

const shoes = (values: string[], ...ones: Extras[]): Bought => ({ of: 'shoes', values, ones });
const cost = (bought: Bought[]) => bought.reduce((sum, b) => sum + b.ones.reduce((s, o) => s + priceWith(thing(b.of), b.values) + costOf(o), 0), 0);
const premium = [shoes(['Premium', 'White'], { sole: 1, reglue: 1, rush: 1, laces: 2 })];
const three = [shoes(['Deep', 'Colored'], { rush: 1 }, { rush: 1, repel: 1 }, { rush: 1 })];
const ORDERS: Order[] = [
    { number: 35, name: 'Ben', stage: 'to_do', status: 'Waiting since 1:05 PM', bought: premium, owed: cost(premium) },
    { number: 36, name: 'Mia', stage: 'to_do', status: 'Waiting since 1:20 PM', bought: [shoes(['Basic', 'Colored'], {})], owed: 0 },
    { number: 33, name: 'Ana', stage: 'in_progress', status: 'Started 2:41 PM', bought: [shoes(['Deep', 'White'], {}, { repel: 1 })], owed: 0 },
    { number: 31, name: 'Liza', stage: 'ready', status: 'Ready since 11:30 AM', bought: three, owed: cost(three) },
];

const boughtText = (b: Bought) => `${b.ones.length > 1 ? `${b.ones.length} × ` : ''}${[thing(b.of).name, ...b.values].join(', ')}`;
const taken = (o: Extras) => Object.entries(o).filter(([, n]) => n > 0);
/** The add-ons of an order, each named once: two, and how many more. */
const addOnsText = ({ bought }: Order) => {
    const names = [...new Set(bought.flatMap((b) => b.ones.flatMap((o) => taken(o).map(([id]) => thing(id).name))))];

    return names.slice(0, 2).join(', ') + (names.length > 2 ? ` and ${names.length - 2} more` : '');
};
const together = (a: Extras, b: Extras) => taken(b).reduce((all, [id, n]) => ({ ...all, [id]: (all[id] ?? 0) + n }), a);

/** The owner's Queue, with the add-ons of each order and a way to add some later (024 US4). */
export default function Queue() {
    const [orders, setOrders] = useState(ORDERS);
    const [number, setNumber] = useState<number>();
    const [view, setView] = useState<View>({ what: 'order' });
    const order = orders.find((o) => o.number === number);
    const change = (of: Order, changed: Partial<Order>) => setOrders((all) => all.map((o) => (o === of ? { ...o, ...changed } : o)));
    const open = (of: Order, what: 'order' | 'take' = 'order') => {
        setNumber(of.number);
        setView({ what });
    };
    const close = () => setNumber(undefined);
    const back = () => setView({ what: 'order' });
    const step = (of: Order) => {
        if (of.stage === 'ready') {
            return of.owed ? open(of, 'take') : setOrders((all) => all.filter((o) => o !== of));
        }

        change(of, of.stage === 'to_do' ? { stage: 'in_progress', status: 'Started just now' } : { stage: 'ready', status: 'Ready just now' });
    };

    return (
        <>
            <div className="grid grid-cols-[repeat(auto-fit,minmax(min(17rem,100%),1fr))] items-start gap-x-5 gap-y-8 pt-4">
                {STAGES.map((stage) => {
                    const inStage = orders.filter((o) => o.stage === stage);

                    return (
                        inStage.length > 0 && (
                            <section key={stage} aria-labelledby={`stage-${stage}`} className="flex flex-col gap-3">
                                <h2 id={`stage-${stage}`} className="flex items-center gap-3 text-xl leading-tight font-bold tracking-[-.03em]">
                                    <StageSign stage={stage} />
                                    <span>
                                        {stageText(stage)} <span className="text-muted-foreground tabular-nums">{inStage.length}</span>
                                    </span>
                                </h2>
                                <ul className="flex flex-col gap-2">
                                    {inStage.map((o) => (
                                        <li key={o.number}>
                                            <Row order={o} onOpen={() => open(o)} onStep={() => step(o)} />
                                        </li>
                                    ))}
                                </ul>
                            </section>
                        )
                    );
                })}
            </div>
            {order && view.what === 'order' && (
                <FormOverlay title={`Order ${order.number}`} onClose={close}>
                    <Opened order={order} onStep={() => step(order)} onTake={() => setView({ what: 'take' })} onAdd={(line, at) => setView({ what: 'pick', line, at, ones: order.bought[line].ones.map(() => ({})) })} />
                </FormOverlay>
            )}
            {order && view.what === 'take' && (
                <FormOverlay title={`Order ${order.number}`} onClose={back}>
                    <Take
                        order={order}
                        onTaken={() => {
                            change(order, { owed: 0 });
                            back();
                        }}
                    />
                </FormOverlay>
            )}
            {order && view.what === 'pick' && (
                <AddOnPicking
                    of={thing(order.bought[view.line].of)}
                    values={order.bought[view.line].values}
                    had={order.bought[view.line].ones}
                    ones={view.ones}
                    at={view.at}
                    onAt={(at) => setView({ ...view, at })}
                    onChange={(ones) => setView({ ...view, ones })}
                    onClose={back}
                    onDone={() => setView({ ...view, what: 'pay' })}
                />
            )}
            {order && view.what === 'pay' && (
                <FormOverlay title={`Add to order ${order.number}`} onClose={back}>
                    <PayNew
                        bought={order.bought[view.line]}
                        ones={view.ones}
                        onBack={() => setView({ ...view, what: 'pick' })}
                        onRecord={(later, amount) => {
                            const added = order.bought.map((b, i) => (i === view.line ? { ...b, ones: b.ones.map((o, at) => together(o, view.ones[at])) } : b));
                            change(order, { bought: added, owed: order.owed + (later ? amount : 0) });
                            back();
                        }}
                    />
                </FormOverlay>
            )}
        </>
    );
}

function Owed({ order }: { order: Order }) {
    return (
        order.owed > 0 && (
            <Badge variant="outline" className="text-warning">
                Not paid {pesos(order.owed)}
            </Badge>
        )
    );
}

/** As components/OrderRow.tsx, with the add-ons after what was bought. */
function Row({ order, onOpen, onStep }: { order: Order; onOpen: () => void; onStep: () => void }) {
    const addOns = addOnsText(order);

    return (
        <div className="overflow-hidden rounded-[10px] bg-[#1c1c1c]">
            <Button type="button" variant="secondary" className="h-auto w-full items-start justify-start gap-4 rounded-[10px] bg-transparent px-4 py-3 text-left font-normal whitespace-normal hover:bg-[#262626]" onClick={onOpen}>
                <span className="min-w-12 shrink-0 text-4xl leading-none font-bold tracking-[-.04em] tabular-nums">{order.number}</span>
                <span className="flex min-w-0 flex-1 flex-col items-start gap-0.5">
                    <span className="text-base font-semibold wrap-anywhere">{order.name}</span>
                    <span className="text-sm wrap-anywhere">{order.bought.map(boughtText).join(', ')}</span>
                    {addOns && (
                        <span className="text-sm font-semibold wrap-anywhere">
                            <span className="sr-only">Add-ons: </span>
                            {addOns}
                        </span>
                    )}
                    <span className="text-sm text-muted-foreground">{order.status}</span>
                    <Owed order={order} />
                </span>
                <ThingPicture of={thing(order.bought[0].of)} size={56} />
            </Button>
            <div className="px-4 pb-3">
                <Button type="button" size="sm" aria-label={`${NEXT[order.stage]}, order ${order.number}`} onClick={onStep}>
                    {NEXT[order.stage]}
                </Button>
            </div>
        </div>
    );
}

/** The add-ons of one single item, with their amounts where they are paid. */
function Taken({ of, amounts = false }: { of: Extras; amounts?: boolean }) {
    return taken(of).map(([id, n]) => (
        <p key={id} className="flex min-h-9 items-center gap-2.5 text-sm">
            <ThingPicture of={thing(id)} size={32} />
            <span className="min-w-0 flex-1 font-semibold wrap-anywhere">{n > 1 ? `${n} × ${thing(id).name}` : thing(id).name}</span>
            {amounts && <span className="tabular-nums">{pesos(n * thing(id).price)}</span>}
        </p>
    ));
}

const Place = ({ at }: { at: number }) => <span className="mt-0.5 grid h-8 min-w-8 place-items-center rounded-full bg-[#383838] px-1 text-sm font-bold tabular-nums">{at + 1}</span>;

function Bare({ of: { of, values, ones }, many = true }: { of: Bought; many?: boolean }) {
    return (
        <div className="flex items-start gap-2.5">
            <ThingPicture of={thing(of)} size={42} />
            <div className="min-w-0 flex-1">
                <p className="font-semibold wrap-anywhere">{thing(of).name}</p>
                {values.length > 0 && <p className="text-sm text-muted-foreground">{values.join(', ')}</p>}
            </div>
            {many && <span className="text-muted-foreground">× {ones.length}</span>}
        </div>
    );
}

/** As components/OrderSheet.tsx, with a row for each single item that offers add-ons. */
function Opened({ order, onStep, onTake, onAdd }: { order: Order; onStep: () => void; onTake: () => void; onAdd: (line: number, at: number) => void }) {
    const bought = useId();

    return (
        <>
            <OverlayBody>
                <div className="flex items-center gap-4">
                    <p aria-hidden="true" className="text-6xl leading-none font-bold tracking-[-.05em] tabular-nums">
                        {order.number}
                    </p>
                    <div className="flex min-w-0 flex-1 flex-col items-start gap-1">
                        <p className="text-lg leading-tight font-bold wrap-anywhere">{order.name}</p>
                        <span className="flex items-center gap-2 text-muted-foreground">
                            <StageSign stage={order.stage} />
                            {stageText(order.stage)}
                        </span>
                    </div>
                    <Button type="button" variant="outline" size="sm" aria-label="Change the name">
                        Change
                    </Button>
                </div>
                <section>
                    <h3 id={bought} className="mb-2 font-bold">
                        Bought
                    </h3>
                    <ul aria-labelledby={bought} className="flex flex-col gap-4">
                        {order.bought.map((b, line) => (
                            <li key={line} className="flex flex-col gap-2">
                                <Bare of={b} />
                                <ul aria-label={`Each ${thing(b.of).name}`} className="flex flex-col gap-3 pl-5">
                                    {b.ones.map((o, at) => (
                                        <li key={at} className="flex items-start gap-2">
                                            {b.ones.length > 1 && <Place at={at} />}
                                            <div className="flex min-w-0 flex-1 flex-col gap-1.5">
                                                <Taken of={o} />
                                                <div className="flex flex-wrap gap-1.5">
                                                    <Button type="button" variant="outline" className="gap-1.5 px-2.5 text-sm">
                                                        <Camera />
                                                        Add photo
                                                    </Button>
                                                    <Button type="button" variant="outline" aria-label={`Add-ons, ${thing(b.of).name} ${at + 1}`} className="gap-1.5 px-2.5 text-sm" onClick={() => onAdd(line, at)}>
                                                        <Plus />
                                                        Add-ons
                                                    </Button>
                                                </div>
                                            </div>
                                        </li>
                                    ))}
                                </ul>
                            </li>
                        ))}
                    </ul>
                </section>
                {order.owed > 0 && (
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <p>
                            <span className="block text-sm text-muted-foreground">Owed</span>
                            <strong className="text-xl font-bold text-warning tabular-nums">{pesos(order.owed)}</strong>
                        </p>
                        {order.stage !== 'ready' && (
                            <Button type="button" variant="outline" onClick={onTake}>
                                Take payment
                            </Button>
                        )}
                    </div>
                )}
                <ol aria-label="Services" className="grid grid-cols-4 gap-1.5 text-sm">
                    {TRACK.map((at) => (
                        <li key={at} aria-current={at === order.stage ? 'step' : undefined} className={cn('border-t-4 pt-1.5', at === order.stage ? 'border-primary font-bold' : 'text-muted-foreground')}>
                            {stageText(at)}
                        </li>
                    ))}
                </ol>
                <p>{order.status}</p>
                <Button type="button" onClick={onStep}>
                    {order.stage === 'ready' && order.owed > 0 ? 'Take payment' : NEXT[order.stage]}
                </Button>
            </OverlayBody>
            <OverlayDone label="Close" />
        </>
    );
}

function Amount({ label, minor }: { label: string; minor: number }) {
    return (
        <p>
            <span className="block text-sm text-muted-foreground">{label}</span>
            <strong className="block text-[2.625rem] leading-[1.1] font-bold tracking-[-.05em] tabular-nums">{pesos(minor)}</strong>
        </p>
    );
}

const Payment = ({ payBy, onPayBy, later }: { payBy: string; onPayBy: (payBy: string) => void; later?: boolean }) => <PaymentChoice methods={METHODS} later={later} payBy={payBy} onPayBy={onPayBy} reference="" onReference={() => {}} totalMinor={0} errors={{}} />;

/** Only what is new, what it costs and how it is paid. */
function PayNew({ bought, ones, onBack, onRecord }: { bought: Bought; ones: Extras[]; onBack: () => void; onRecord: (later: boolean, amount: number) => void }) {
    const [payBy, setPayBy] = useState(CASH);
    const amount = ones.reduce((sum, o) => sum + costOf(o), 0);

    return (
        <>
            <OverlayBody>
                <Amount label="Total" minor={amount} />
                <div className="flex flex-col gap-2">
                    <Bare of={bought} many={false} />
                    <ul aria-label="New add-ons" className="flex flex-col gap-3 pl-5">
                        {ones.map(
                            (o, at) =>
                                taken(o).length > 0 && (
                                    <li key={at} className="flex items-start gap-2">
                                        {ones.length > 1 && <Place at={at} />}
                                        <div className="flex min-w-0 flex-1 flex-col gap-1.5">
                                            <Taken of={o} amounts />
                                        </div>
                                    </li>
                                ),
                        )}
                    </ul>
                </div>
                <Payment later payBy={payBy} onPayBy={setPayBy} />
            </OverlayBody>
            <OverlayFooter>
                <Button type="button" onClick={() => onRecord(payBy === LATER, amount)}>
                    {payBy === LATER ? 'Add, pay later' : `Take ${pesos(amount)}`}
                </Button>
                <Button type="button" variant="outline" onClick={onBack}>
                    Back
                </Button>
            </OverlayFooter>
        </>
    );
}

/** As components/TakePayment.tsx: all that is owed, for all sales of the order. */
function Take({ order, onTaken }: { order: Order; onTaken: () => void }) {
    const [payBy, setPayBy] = useState(CASH);

    return (
        <>
            <OverlayBody>
                <Amount label="Owed" minor={order.owed} />
                <Payment payBy={payBy} onPayBy={setPayBy} />
            </OverlayBody>
            <OverlayFooter>
                <Button type="button" onClick={onTaken}>
                    Take {pesos(order.owed)}
                </Button>
            </OverlayFooter>
        </>
    );
}
