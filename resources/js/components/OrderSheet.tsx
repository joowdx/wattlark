import { useState } from 'react';
import FormError from '@/components/FormError';
import FormOverlay from '@/components/FormOverlay';
import type { FormErrors } from '@/components/FormError';
import LoadSteps from '@/components/LoadSteps';
import type { Asked } from '@/components/LoadSteps';
import MachinePicker from '@/components/MachinePicker';
import NameField from '@/components/NameField';
import NotReached from '@/components/NotReached';
import {
    OverlayBody,
    OverlayDone,
    OverlayForm,
} from '@/components/OverlayForm';
import { VoidBadge } from '@/components/OrderRow';
import PackedQuestions from '@/components/PackedQuestions';
import ReasonForm from '@/components/ReasonForm';
import ReleasedOrder from '@/components/ReleasedOrder';
import ReleaseForm from '@/components/ReleaseForm';
import SheetView from '@/components/SheetView';
import StageSign from '@/components/StageSign';
import { Button } from '@/components/ui/button';
import { useMarkStep } from '@/hooks/useMarkStep';
import { useOverlay } from '@/hooks/useOverlay';
import { runOf, stageText, unmarkedRuns } from '@/lib/queue';
import { orderNames } from '@/lib/routes';
import { newKey } from '@/lib/submitKey';
import type { OrderRow as Order, QueueMachine, StepSent } from '@/types';

type Queue = {
    orders: Order[];
    machines: QueueMachine[];
    now: number;
    tz: string;
};

type View = Asked | { ask: 'packed' | 'release' | 'name' } | null;

/** An order of the queue, over the page: where it is, its next step, and what else can be done. */
export default function OrderSheet({
    order,
    onClose,
    ...queue
}: Queue & { order: Order; onClose: () => void }) {
    return (
        <FormOverlay title={`Order ${order.number}`} onClose={onClose}>
            <Steps order={order} {...queue} />
        </FormOverlay>
    );
}

function Steps({ order, ...queue }: Queue & { order: Order }) {
    const { close, setBusy } = useOverlay();
    const [view, setView] = useState<View>(null);
    const { mark, errors, unreached, sending } = useMarkStep(order.id, {
        onStart: () => setBusy(true),
        onFinish: () => setBusy(false),
        onMarked: close,
        // The page has the order as it is now, so the steps start over from there.
        onRefused: ({ _code }) => _code === 'order_changed' && setView(null),
    });
    const send = (...steps: StepSent[]) => mark(steps, order.last_entry);
    const back = () => setView(null);

    if (view?.ask === 'name') {
        return <NameForm order={order} orders={queue.orders} />;
    }

    return (
        <>
            <OverlayBody>
                <FormError errors={formError(errors)} />
                {unreached && <NotReached />}
                {view === null && (
                    <>
                        <Heading
                            order={order}
                            disabled={sending}
                            onRename={() => setView({ ask: 'name' })}
                        />
                        {order.released && (
                            <ReleasedOrder
                                order={order}
                                released={order.released}
                                now={queue.now}
                                tz={queue.tz}
                                error={reasonError(errors)}
                                disabled={sending}
                                onStep={send}
                            />
                        )}
                    </>
                )}
                {view === null && !order.released && (
                    <LoadSteps
                        order={order}
                        machines={queue.machines}
                        now={queue.now}
                        tz={queue.tz}
                        disabled={sending}
                        onAsk={setView}
                        onStep={send}
                        onPacked={() =>
                            unmarkedRuns(order).length > 0
                                ? setView({ ask: 'packed' })
                                : send({ step: 'packed' })
                        }
                        onRelease={() => setView({ ask: 'release' })}
                    />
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
                        onPick={({ id }, others) =>
                            send({
                                step: view.step,
                                run: runOf(view.run),
                                machine_id: id,
                                others,
                            })
                        }
                        onBack={back}
                    />
                )}
                {view?.ask === 'not_done' && (
                    <SheetView title="Not done">
                        <ReasonForm
                            label={`Why is the ${view.run.kind === 'washer' ? 'wash' : 'dry'} not done?`}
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
                {view?.ask === 'release' && (
                    <ReleaseForm
                        order={order}
                        error={reasonError(errors)}
                        disabled={sending}
                        onStep={send}
                        onBack={back}
                    />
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
            <OverlayDone label="Close" />
        </>
    );
}

function Heading({
    order,
    disabled,
    onRename,
}: {
    order: Order;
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
                <p className="flex items-center gap-2 text-muted-foreground">
                    <StageSign stage={order.stage} />
                    {stageText(order.stage)}
                </p>
                {order.void && <VoidBadge state={order.void} />}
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

function NameForm({ order, orders }: { order: Order; orders: Order[] }) {
    const [name, setName] = useState(order.name ?? '');
    const [submitKey] = useState(newKey);
    const names = [...new Set(orders.flatMap((o) => o.name ?? []))];

    return (
        <OverlayForm
            form={{
                ...orderNames.update.form(order.id),
                transform: () => ({
                    submit_key: submitKey,
                    name: name.trim() || null,
                }),
            }}
            save="Save"
            saving="Saving…"
        >
            {({ errors }) => (
                <NameField
                    value={name}
                    names={names}
                    onChange={setName}
                    error={errors.name}
                />
            )}
        </OverlayForm>
    );
}

/** Says a refusal about the machine too: the list it was picked from is still open. */
function formError(errors: FormErrors): FormErrors {
    return { ...errors, _form: errors._form ?? errors.machine_id };
}

const reasonError = (errors: FormErrors) =>
    errors.reason ?? errors['steps.0.reason'];
