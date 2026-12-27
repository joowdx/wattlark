import { Link, usePage } from '@inertiajs/react';
import { useId, useState } from 'react';
import AddToOrder from '@/components/AddToOrder';
import Bought from '@/components/Bought';
import FormError from '@/components/FormError';
import FormOverlay from '@/components/FormOverlay';
import type { FormErrors } from '@/components/FormError';
import LoadSteps from '@/components/LoadSteps';
import type { Asked } from '@/components/LoadSteps';
import MachinePicker from '@/components/MachinePicker';
import type { Doubt } from '@/components/MachinePicker';
import NameForm from '@/components/NameForm';
import NotReached from '@/components/NotReached';
import OrderStages from '@/components/OrderStages';
import { OverlayBody, OverlayDone } from '@/components/OverlayForm';
import { VoidBadge } from '@/components/OrderRow';
import OwedNow from '@/components/OwedNow';
import PackedQuestions from '@/components/PackedQuestions';
import ReasonForm from '@/components/ReasonForm';
import WhichItem from '@/components/queues/WhichItem';
import QueueSteps from '@/components/QueueSteps';
import Releases from '@/components/Releases';
import ReleaseSteps, { asksFirst } from '@/components/ReleaseSteps';
import type { Which } from '@/components/ReleaseSteps';
import type { StartWith } from '@/components/StepButton';
import SheetView from '@/components/SheetView';
import TakePayment from '@/components/TakePayment';
import { Button } from '@/components/ui/button';
import { useChangePhoto } from '@/hooks/useChangePhoto';
import { useMarkStep } from '@/hooks/useMarkStep';
import { useOverlay } from '@/hooks/useOverlay';
import { offersOf } from '@/lib/offers';
import type { OnSale } from '@/lib/offers';
import type { PictureLimit } from '@/lib/linePhotos';
import { isOut, leftOf } from '@/lib/orderThings';
import { runName, runOf, unmarkedRuns } from '@/lib/queue';
import { photosUntil } from '@/lib/queueParts';
import { orders as orderPages } from '@/lib/routes';
import type {
    OrderRow as Order,
    Queue as OwnQueue,
    QueueMachine,
    SharedProps,
    StepSent,
    Till,
} from '@/types';

type Queue = {
    orders: Order[];
    queues: OwnQueue[];
    machines: QueueMachine[];
    now: number;
    tz: string;
    onSale: OnSale;
};

type View =
    | (Asked & { doubt?: Doubt })
    | { ask: 'packed' | 'name' | 'pay' }
    | { ask: 'release'; which: Which }
    | null;

/** An order of the queue, over the page: where it is, its next step, and what else can be done. */
export default function OrderSheet({
    order,
    startWith,
    onClose,
    ...queue
}: Queue & {
    order: Order;
    till: Till;
    photoLimit: PictureLimit;
    /** What it asks first; without it, it shows the order. */
    startWith?: StartWith;
    onClose: () => void;
}) {
    return (
        <FormOverlay title={`Order ${order.number}`} onClose={onClose}>
            {typeof startWith === 'object' ? (
                <WhichItem order={order} {...startWith} />
            ) : (
                <Steps
                    order={order}
                    releasing={startWith === 'release'}
                    {...queue}
                />
            )}
        </FormOverlay>
    );
}

function Steps({
    order,
    till,
    photoLimit,
    releasing,
    ...queue
}: Queue & {
    order: Order;
    till: Till;
    photoLimit: PictureLimit;
    /** It starts with the release. */
    releasing: boolean;
}) {
    const { close, setBusy } = useOverlay();
    const boughtId = useId();
    const { currentShop } = usePage<SharedProps>().props;
    /** The single item that gets more, by its key. */
    const [addingTo, setAddingTo] = useState<string>();
    const [view, setView] = useState<View>(
        releasing ? { ask: 'release', which: 'all' } : null,
    );
    const busy = {
        onStart: () => setBusy(true),
        onFinish: () => setBusy(false),
    };
    const photo = useChangePhoto(order.id, photoLimit, busy);
    const step = useMarkStep(order.id, {
        ...busy,
        onMarked: close,
        onRefused: ({ _code }, [step]) => {
            if (_code === 'order_changed' || _code === 'already_released') {
                // The page has the order as it is now, so the steps start over from there.
                setView(null);
            } else if (_code === 'machine_running' && 'machine_id' in step) {
                ask({ machine_id: step.machine_id, running: true });
            }
        },
    });
    const { mark, errors, unreached } = step;
    const sending = step.sending || photo.sending !== null;
    const ask = (doubt?: Doubt) =>
        setView((v) => (v?.ask === 'machine' ? { ...v, doubt } : v));
    const send = (...steps: StepSent[]) => mark(steps, order.last_entry);
    const back = () => setView(null);
    const packed = () =>
        unmarkedRuns(order).length > 0
            ? setView({ ask: 'packed' })
            : send({ step: 'packed' });

    if (view?.ask === 'name') {
        return <NameForm order={order} known={queue.orders} />;
    }

    if (view?.ask === 'pay') {
        return <TakePayment order={order} till={till} />;
    }

    const trouble = (
        <>
            <FormError errors={formError(errors)} />
            {unreached && <NotReached />}
        </>
    );

    if (view?.ask === 'release') {
        return (
            <ReleaseSteps
                order={order}
                queues={queue.queues}
                till={till}
                which={view.which}
                error={reasonError(errors)}
                disabled={sending}
                trouble={trouble}
                onStep={send}
                onBack={back}
            />
        );
    }

    const release = (which: Which) =>
        asksFirst(order, which)
            ? setView({ ask: 'release', which })
            : send({ step: 'released' });
    const left = leftOf(order).length;

    return (
        <>
            <OverlayBody>
                {trouble}
                {view === null && (
                    <>
                        <Heading
                            order={order}
                            queues={queue.queues}
                            disabled={sending}
                            onRename={() => setView({ ask: 'name' })}
                        />
                        <section>
                            <h3 id={boughtId} className="mb-1 font-bold">
                                Bought
                            </h3>
                            <Bought
                                items={order.items}
                                labelledBy={boughtId}
                                tz={queue.tz}
                                changing={{ ...photo, busy: sending }}
                                adding={
                                    canGetMore(order)
                                        ? {
                                              busy: sending,
                                              offers: (id) =>
                                                  offersOf(id, queue.onSale)
                                                      .offered.length > 0,
                                              isOut: (single) =>
                                                  isOut(order, single),
                                              onAdd: ({ key }) =>
                                                  setAddingTo(key),
                                          }
                                        : undefined
                                }
                            />
                            {photosUntil(order).map((until) => (
                                <p
                                    key={until}
                                    className="mt-2 text-sm text-muted-foreground"
                                >
                                    {until}
                                </p>
                            ))}
                        </section>
                        {order.owed && (
                            <OwedNow
                                owed={order.owed}
                                disabled={sending}
                                onPay={() => setView({ ask: 'pay' })}
                            />
                        )}
                        {order.laundry && !order.released && (
                            <>
                                {order.queues.length > 0 && (
                                    <h3 className="font-bold">Laundry</h3>
                                )}
                                <LoadSteps
                                    order={order}
                                    machines={queue.machines}
                                    now={queue.now}
                                    tz={queue.tz}
                                    disabled={sending}
                                    onAsk={setView}
                                    onStep={send}
                                    onPacked={packed}
                                />
                            </>
                        )}
                        {queue.queues
                            .filter(({ id }) =>
                                order.queues.some((q) => q.queue_id === id),
                            )
                            .map((own) => (
                                <QueueSteps
                                    key={own.id}
                                    order={order}
                                    queue={own}
                                    now={queue.now}
                                    tz={queue.tz}
                                    disabled={sending}
                                    onStep={send}
                                />
                            ))}
                        <Releases
                            order={order}
                            now={queue.now}
                            tz={queue.tz}
                            error={reasonError(errors)}
                            disabled={sending}
                            onStep={send}
                        />
                    </>
                )}
                {view?.ask === 'machine' && (
                    <MachinePicker
                        {...queue}
                        title={
                            view.step === 'put_in'
                                ? `Put in a ${view.run.kind}`
                                : `Which ${view.run.kind} is it in?`
                        }
                        kind={view.run.kind}
                        order={order}
                        disabled={sending}
                        doubt={view.doubt}
                        onDoubt={ask}
                        onPick={({ id }, said) =>
                            send({
                                step: view.step,
                                run: runOf(view.run),
                                machine_id: id,
                                ...said,
                            })
                        }
                        onBack={back}
                    />
                )}
                {view?.ask === 'not_done' && (
                    <SheetView title="Not done">
                        <ReasonForm
                            label={`Why is ${runName(view.run, order.runs)} not done?`}
                            save="Save"
                            error={reasonError(errors)}
                            disabled={sending}
                            onSave={(reason) =>
                                send({
                                    step: 'not_done',
                                    run: runOf(view.run),
                                    reason,
                                })
                            }
                        >
                            <Button
                                type="button"
                                variant="outline"
                                disabled={sending}
                                onClick={back}
                            >
                                Back
                            </Button>
                        </ReasonForm>
                    </SheetView>
                )}
                {view?.ask === 'packed' && (
                    <PackedQuestions
                        {...queue}
                        order={order}
                        disabled={sending}
                        onAnswered={(steps) => send(...steps)}
                        onBack={back}
                    />
                )}
            </OverlayBody>
            <OverlayDone label="Close">
                {view === null && left > 0 && (
                    <Button disabled={sending} onClick={() => release('all')}>
                        Release
                    </Button>
                )}
                {view === null && left > 1 && (
                    <Button
                        variant="outline"
                        disabled={sending}
                        onClick={() => release('some')}
                    >
                        Release some
                    </Button>
                )}
            </OverlayDone>
            {addingTo !== undefined && (
                <AddToOrder
                    order={order}
                    single={addingTo}
                    onSale={queue.onSale}
                    till={till}
                    currency={currentShop?.currency ?? 'PHP'}
                    onClose={() => setAddingTo(undefined)}
                />
            )}
        </>
    );
}

const canGetMore = (order: Order) => !order.released && order.void !== 'voided';

function Heading({
    order,
    queues,
    disabled,
    onRename,
}: {
    order: Order;
    queues: OwnQueue[];
    disabled: boolean;
    onRename: () => void;
}) {
    return (
        <div className="flex items-center gap-4">
            <p
                aria-hidden="true"
                className="text-6xl leading-none font-bold tracking-[-.05em] tabular-nums"
            >
                {order.number}
            </p>
            <div className="flex min-w-0 flex-1 flex-col items-start gap-1">
                <p className="text-lg leading-tight font-bold wrap-anywhere">
                    {order.name ?? (
                        <span className="text-muted-foreground">No name</span>
                    )}
                </p>
                <OrderStages order={order} queues={queues} />
                {order.void && <VoidBadge state={order.void} />}
                <Link
                    href={orderPages.show.url(order.id)}
                    className="inline-flex min-h-11 items-center font-semibold underline underline-offset-4"
                >
                    Every step
                </Link>
            </div>
            <Button
                variant="outline"
                size="sm"
                aria-label="Change the name"
                disabled={disabled}
                onClick={onRename}
            >
                Change
            </Button>
        </div>
    );
}

/** Says a refusal about the machine too, but not that it runs: that is what its question says. */
function formError(errors: FormErrors): FormErrors {
    if (errors._code === 'machine_running') {
        return {};
    }

    return { ...errors, _form: errors._form ?? errors.machine_id };
}

const reasonError = (errors: FormErrors) =>
    errors.reason ?? errors['steps.0.reason'];
