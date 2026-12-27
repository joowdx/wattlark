import type { ReactNode } from 'react';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import SheetView from '@/components/SheetView';
import ThingPicture from '@/components/ThingPicture';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { isReady, leftOf, thingName } from '@/lib/orderThings';
import { partName, partsOf, stepName } from '@/lib/queueParts';
import { cn } from '@/lib/utils';
import type { OrderRow, Queue } from '@/types';

/** What is left of an order, by queue, to tick what goes home now (AS4-2). */
export default function ReleaseSome({
    order,
    queues,
    ticked,
    disabled,
    trouble,
    onTick,
    onRelease,
    onBack,
}: {
    order: OrderRow;
    queues: Queue[];
    /** The keys of the things that go. */
    ticked: string[];
    disabled: boolean;
    /** Why the last try failed. */
    trouble: ReactNode;
    onTick: (keys: string[]) => void;
    onRelease: () => void;
    onBack: () => void;
}) {
    const left = leftOf(order);
    const turn = (keys: string[], on: boolean) =>
        onTick(
            left
                .map(({ key }) => key)
                .filter((key) =>
                    keys.includes(key) ? on : ticked.includes(key),
                ),
        );
    const parts = partsOf(order)
        .map((part) => ({ part, things: leftOf(order, part) }))
        .filter(({ things }) => things.length > 0);

    return (
        <>
            <OverlayBody>
                {trouble}
                <SheetView title="What goes home now?">
                    {parts.map(({ part, things }) => {
                        const keys = things.map(({ key }) => key);
                        const on = keys.filter((k) => ticked.includes(k));
                        const name = partName(part, queues);

                        return (
                            <fieldset key={part} className="flex flex-col">
                                <legend className="sr-only">{name}</legend>
                                <label className="flex min-h-12 cursor-pointer items-center gap-3 border-b font-bold">
                                    <Checkbox
                                        aria-label={`All of ${name}`}
                                        disabled={disabled}
                                        checked={
                                            on.length === keys.length ||
                                            (on.length > 0 && 'indeterminate')
                                        }
                                        onCheckedChange={(to) =>
                                            turn(keys, to === true)
                                        }
                                    />
                                    <span className="wrap-anywhere">
                                        {name}
                                    </span>
                                </label>
                                {things.map((thing) => (
                                    <label
                                        key={thing.key}
                                        className="flex min-h-15 cursor-pointer items-center gap-3 py-1.5 pl-6"
                                    >
                                        <Checkbox
                                            disabled={disabled}
                                            checked={ticked.includes(thing.key)}
                                            onCheckedChange={(to) =>
                                                turn([thing.key], to === true)
                                            }
                                        />
                                        <ThingPicture
                                            things={[thing]}
                                            size={44}
                                        />
                                        <span className="min-w-0 flex-1">
                                            <span className="block font-semibold wrap-anywhere">
                                                {thingName(thing)}
                                            </span>
                                            {thing.with && (
                                                <span className="block text-sm wrap-anywhere text-muted-foreground">
                                                    {thing.with}
                                                </span>
                                            )}
                                        </span>
                                        <span
                                            className={cn(
                                                'max-w-2/5 text-right text-sm wrap-anywhere',
                                                isReady(thing)
                                                    ? 'font-semibold text-primary'
                                                    : 'text-muted-foreground',
                                            )}
                                        >
                                            {stepName(thing, queues)}
                                        </span>
                                    </label>
                                ))}
                            </fieldset>
                        );
                    })}
                </SheetView>
            </OverlayBody>
            <OverlayFooter>
                <Button
                    disabled={disabled || ticked.length === 0}
                    onClick={onRelease}
                >
                    {releaseText(ticked.length, left.length)}
                </Button>
                <Button variant="outline" disabled={disabled} onClick={onBack}>
                    Back
                </Button>
            </OverlayFooter>
        </>
    );
}

function releaseText(ticked: number, left: number): string {
    if (ticked === 0) {
        return 'Release';
    }

    return ticked === left ? 'Release all' : `Release ${ticked} of ${left}`;
}
