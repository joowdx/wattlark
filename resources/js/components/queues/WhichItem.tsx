import FormError from '@/components/FormError';
import NotReached from '@/components/NotReached';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import SheetView from '@/components/SheetView';
import ThingPicture from '@/components/ThingPicture';
import { Button } from '@/components/ui/button';
import { useMarkStep } from '@/hooks/useMarkStep';
import { useOverlay } from '@/hooks/useOverlay';
import { thingName } from '@/lib/orderThings';
import type { OrderThing } from '@/lib/orderThings';
import { inStep, markOf, nextStep } from '@/lib/queueParts';
import type { OrderRow, Queue } from '@/types';

/** The things of an order that are in one step: a tap takes that one on, or all of them (AS3-5). */
export default function WhichItem({
    order,
    queue,
    step,
}: {
    order: OrderRow;
    queue: Queue;
    step: string;
}) {
    const { close, leave, setBusy } = useOverlay();
    const { mark, errors, unreached, sending } = useMarkStep(order.id, {
        onStart: () => setBusy(true),
        onFinish: () => setBusy(false),
        onMarked: close,
    });
    const here = inStep(order, queue, step);
    const next = nextStep(queue, step);
    const go = (things: OrderThing[]) =>
        next && mark([markOf(queue, step, next, things)], order.last_entry);

    return (
        <>
            <OverlayBody>
                <FormError errors={errors} />
                {unreached && <NotReached />}
                {next && here.length > 0 ? (
                    <SheetView
                        title={
                            next.to === 'ready'
                                ? 'Which one is ready?'
                                : `Which one goes to ${next.name}?`
                        }
                    >
                        <ul className="flex flex-col gap-2">
                            {here.map((thing) => (
                                <li key={thing.key}>
                                    <Button
                                        variant="secondary"
                                        className="h-auto min-h-16 w-full justify-start gap-3 rounded-[10px] px-3 py-2 text-left whitespace-normal"
                                        disabled={sending}
                                        onClick={() => go([thing])}
                                    >
                                        <ThingPicture
                                            things={[thing]}
                                            size={48}
                                        />
                                        <span className="min-w-0 flex-1">
                                            <span className="block font-semibold wrap-anywhere">
                                                {thingName(thing)}
                                            </span>
                                            {thing.with && (
                                                <span className="block text-sm font-normal wrap-anywhere text-muted-foreground">
                                                    {thing.with}
                                                </span>
                                            )}
                                        </span>
                                    </Button>
                                </li>
                            ))}
                        </ul>
                    </SheetView>
                ) : (
                    <p role="alert">Nothing of this order is here any more.</p>
                )}
            </OverlayBody>
            <OverlayFooter>
                {next && here.length > 0 && (
                    <Button disabled={sending} onClick={() => go(here)}>
                        {here.length > 1 ? `All ${here.length}` : next.text}
                    </Button>
                )}
                <Button
                    variant="outline"
                    disabled={sending}
                    onClick={() => leave()}
                >
                    Back
                </Button>
            </OverlayFooter>
        </>
    );
}
