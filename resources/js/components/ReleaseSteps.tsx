import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';
import { OverlayBody, OverlayDone } from '@/components/OverlayForm';
import ReleaseSome from '@/components/queues/ReleaseSome';
import ReasonForm from '@/components/ReasonForm';
import SheetView from '@/components/SheetView';
import TakePayment from '@/components/TakePayment';
import { Button } from '@/components/ui/button';
import { useOverlay } from '@/hooks/useOverlay';
import { isReady, leftOf, sentThings, thingName } from '@/lib/orderThings';
import { notReadyText } from '@/lib/queueParts';
import type { OrderRow, Queue, StepSent, Till } from '@/types';

/** All that is left, or what is ticked in the list. */
export type Which = 'all' | 'some';

type View =
    | { ask: 'owed' | 'pay' | 'free' }
    | { ask: 'list'; ticked: string[] }
    | { ask: 'why'; keys: string[]; ticked?: string[] };

/** What a release asks once the order is paid; null when it needs nothing more (contracts/app-ui.md). */
function nextView(order: OrderRow, which: Which): View | null {
    const left = leftOf(order);
    const ready = left.filter(isReady);
    const keys = (things: typeof left) => things.map(({ key }) => key);

    if (which === 'some') {
        return { ask: 'list', ticked: [] };
    }

    if (ready.length === left.length) {
        return null;
    }

    return left.length > 1
        ? { ask: 'list', ticked: keys(ready.length > 0 ? ready : left) }
        : { ask: 'why', keys: keys(left) };
}

/** The question that still makes sense: another device may have taken the payment or released things meanwhile. */
function viewNow(asked: View | null, order: OrderRow, next: View | null) {
    if (asked?.ask === 'pay') {
        return asked;
    }

    if (order.released) {
        return null;
    }

    if ((asked?.ask === 'owed' || asked?.ask === 'free') && !order.owed) {
        return next;
    }

    if (
        asked?.ask === 'why' &&
        !leftOf(order).some(({ key }) => asked.keys.includes(key))
    ) {
        return { ask: 'list' as const, ticked: [] };
    }

    return asked;
}

/** Whether `Release` has something to ask before it releases. */
export const asksFirst = (order: OrderRow, which: Which) =>
    order.owed !== null || nextView(order, which) !== null;

/** The questions before a release: the payment, what goes home, and why what is not ready does (AS4-1 to AS4-11). */
export default function ReleaseSteps({
    order,
    queues,
    till,
    which,
    error,
    disabled,
    trouble,
    onStep,
    onBack,
}: {
    order: OrderRow;
    queues: Queue[];
    till: Till;
    which: Which;
    /** Why the reason was refused. */
    error?: string;
    disabled: boolean;
    trouble: ReactNode;
    onStep: (step: StepSent) => void;
    onBack: () => void;
}) {
    const { close } = useOverlay();
    const next = nextView(order, which);
    const [asked, setView] = useState<View | null>(() =>
        order.owed ? { ask: 'owed' } : next,
    );
    const view = viewNow(asked, order, next);
    /** Why it goes home without payment. */
    const [whyUnpaid, setWhyUnpaid] = useState<string>();
    const unpaid = order.owed ? whyUnpaid : undefined;
    const left = leftOf(order);
    const notPaid = `Not paid ${order.owed?.text}.`;
    const release = (keys: string[], reason = unpaid) => {
        const going = left.filter((t) => keys.includes(t.key));
        onStep({
            step: 'released',
            ...(going.length < left.length && { things: sentThings(going) }),
            ...(reason && { reason }),
        });
    };
    const nothingToAsk = view === null;
    useEffect(() => {
        if (nothingToAsk) {
            onBack();
        }
    }, [nothingToAsk, onBack]);
    const notReady = (keys: string[]) =>
        notReadyText(
            left.filter((t) => keys.includes(t.key)),
            queues,
            thingName,
        ) ?? 'Ready';
    const backButton = (onClick: () => void) => (
        <Button
            type="button"
            variant="outline"
            disabled={disabled}
            onClick={onClick}
        >
            Back
        </Button>
    );

    if (view?.ask === 'pay') {
        return (
            <TakePayment
                order={order}
                till={till}
                release={next === null}
                onSaved={next === null ? close : () => setView(next)}
            />
        );
    }

    if (view?.ask === 'list') {
        const ticked = view.ticked.filter((key) =>
            left.some((t) => t.key === key),
        );

        return (
            <ReleaseSome
                order={order}
                queues={queues}
                ticked={ticked}
                disabled={disabled}
                trouble={trouble}
                onTick={(keys) => setView({ ask: 'list', ticked: keys })}
                onRelease={() =>
                    left.every((t) => isReady(t) || !ticked.includes(t.key))
                        ? release(ticked)
                        : setView({ ask: 'why', keys: ticked, ticked })
                }
                onBack={onBack}
            />
        );
    }

    return (
        <>
            <OverlayBody>
                {trouble}
                {view?.ask === 'owed' && (
                    <SheetView title={notPaid}>
                        {next?.ask === 'list' && (
                            <p>
                                The whole order is paid first. Then you choose
                                what goes home.
                            </p>
                        )}
                        <div className="flex flex-wrap gap-2">
                            <Button
                                disabled={disabled}
                                onClick={() => setView({ ask: 'pay' })}
                            >
                                Take payment
                            </Button>
                            <Button
                                variant="outline"
                                disabled={disabled}
                                onClick={() => setView({ ask: 'free' })}
                            >
                                Release without payment
                            </Button>
                            {backButton(onBack)}
                        </div>
                    </SheetView>
                )}
                {view?.ask === 'free' && (
                    <SheetView
                        title={[
                            next?.ask === 'why' &&
                                `${notReadyText(left, queues, thingName)}.`,
                            notPaid,
                        ]
                            .filter(Boolean)
                            .join(' ')}
                    >
                        <ReasonForm
                            key="unpaid"
                            label="Why is it released now?"
                            save="Release without payment"
                            error={error}
                            disabled={disabled}
                            onSave={(reason) => {
                                if (next?.ask === 'list') {
                                    setWhyUnpaid(reason);
                                    setView(next);
                                } else {
                                    release(
                                        left.map(({ key }) => key),
                                        reason,
                                    );
                                }
                            }}
                        >
                            {backButton(() => setView({ ask: 'owed' }))}
                        </ReasonForm>
                    </SheetView>
                )}
                {view?.ask === 'why' && (
                    <SheetView
                        title={
                            unpaid
                                ? `${notReady(view.keys)}. ${notPaid}`
                                : notReady(view.keys)
                        }
                    >
                        <ReasonForm
                            key="early"
                            label="Why is it released now?"
                            save="Release anyway"
                            start={unpaid}
                            error={error}
                            disabled={disabled}
                            onSave={(reason) => release(view.keys, reason)}
                        >
                            {backButton(() =>
                                view.ticked
                                    ? setView({
                                          ask: 'list',
                                          ticked: view.ticked,
                                      })
                                    : onBack(),
                            )}
                        </ReasonForm>
                    </SheetView>
                )}
            </OverlayBody>
            <OverlayDone label="Close" />
        </>
    );
}
