import { useId, useState } from 'react';
import ReasonForm from '@/components/ReasonForm';
import SheetView from '@/components/SheetView';
import { Button } from '@/components/ui/button';
import { namesOf, thingsOf } from '@/lib/orderThings';
import { momentText, soldText } from '@/lib/queue';
import type { OrderRow, StepSent } from '@/types';

/**
 * What of an order went home, when and by whom, and the way back of each release (014 AS3-5, AS3-6; 028
 * AS4-9).
 */
export default function Releases({
    order,
    now,
    tz,
    error,
    disabled = false,
    onStep,
}: {
    order: OrderRow;
    now: number;
    tz: string;
    error?: string;
    disabled?: boolean;
    /** Missing where they are only to look at. */
    onStep?: (step: StepSent) => void;
}) {
    const id = useId();
    /** The release that is taken back. */
    const [asking, setAsking] = useState<string>();
    const several = thingsOf(order).length > 1;
    const notDone = order.runs.filter((r) => r.state === 'not_done');

    if (order.releases.length === 0) {
        return null;
    }

    return (
        <section aria-labelledby={id} className="flex flex-col gap-2">
            <h3 id={id} className="font-bold">
                Released
            </h3>
            <ul className="flex flex-col divide-y">
                {order.releases.map((release) => {
                    const names = namesOf(order, release.things);

                    return (
                        <li
                            key={release.id}
                            className="flex flex-wrap items-center gap-3 py-2.5"
                        >
                            <div className="min-w-48 flex-1 wrap-anywhere">
                                {several && (
                                    <p className="font-semibold">{names}</p>
                                )}
                                <p>
                                    Released {momentText(release.ms, now, tz)},
                                    by {release.by}.
                                </p>
                                {release.reason && (
                                    <p>Reason: {release.reason}</p>
                                )}
                            </div>
                            {onStep && asking !== release.id && (
                                <Button
                                    variant="outline"
                                    aria-label={
                                        order.releases.length > 1
                                            ? `Not released, ${names}`
                                            : undefined
                                    }
                                    disabled={disabled}
                                    onClick={() => setAsking(release.id)}
                                >
                                    Not released
                                </Button>
                            )}
                            {onStep && asking === release.id && (
                                <div className="w-full">
                                    <SheetView title="Not released">
                                        <ReasonForm
                                            label="Why is it back?"
                                            save="Put back in the queue"
                                            error={error}
                                            disabled={disabled}
                                            onSave={(reason) =>
                                                onStep({
                                                    step: 'undo',
                                                    undoes: release.id,
                                                    reason,
                                                })
                                            }
                                        >
                                            <Button
                                                type="button"
                                                variant="outline"
                                                disabled={disabled}
                                                onClick={() =>
                                                    setAsking(undefined)
                                                }
                                            >
                                                Back
                                            </Button>
                                        </ReasonForm>
                                    </SheetView>
                                </div>
                            )}
                        </li>
                    );
                })}
            </ul>
            {order.released && notDone.length > 0 && (
                <p>Not done: {soldText(notDone)}.</p>
            )}
        </section>
    );
}
