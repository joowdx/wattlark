import { Link } from '@inertiajs/react';
import FormOverlay from '@/components/FormOverlay';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import { Button } from '@/components/ui/button';
import { orderInQueue } from '@/lib/queue';
import type { OrderMade } from '@/types';

/** What to write on the bag, right after a sale that made an order (014 AS1-2, 021 AS4-1). */
export default function NewOrder({
    shopId,
    order,
    owed,
    onClose,
}: {
    shopId: string;
    order: OrderMade;
    /** How much, when it is to be paid later. */
    owed: string | null;
    onClose: () => void;
}) {
    return (
        <FormOverlay title="Order" onClose={onClose}>
            <OverlayBody>
                <div className="flex flex-col items-center gap-2 py-4 text-center">
                    <p className="text-8xl leading-none font-bold tracking-[-.05em] tabular-nums">
                        {order.number}
                    </p>
                    {order.name && (
                        <p className="text-2xl font-bold wrap-anywhere">
                            {order.name}
                        </p>
                    )}
                    {owed && (
                        <p className="text-lg font-semibold text-warning">
                            Not paid {owed}
                        </p>
                    )}
                    <p className="text-muted-foreground">
                        Write {order.number} on the bag.
                    </p>
                </div>
            </OverlayBody>
            <OverlayFooter>
                <Button asChild>
                    <Link href={orderInQueue(shopId, order.id)}>
                        Put in a machine
                    </Link>
                </Button>
                <Button type="button" variant="outline" onClick={onClose}>
                    Leave it waiting
                </Button>
            </OverlayFooter>
        </FormOverlay>
    );
}
