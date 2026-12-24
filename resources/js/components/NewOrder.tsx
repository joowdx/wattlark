import FormOverlay from '@/components/FormOverlay';
import { OverlayBody, OverlayDone } from '@/components/OverlayForm';
import type { OrderMade } from '@/types';

/** What to write on the bag, right after a wash or a dry was sold (014 AS1-2). */
export default function NewOrder({
    order,
    onClose,
}: {
    order: OrderMade;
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
                    <p className="text-muted-foreground">
                        Write {order.number} on the bag.
                    </p>
                </div>
            </OverlayBody>
            <OverlayDone label="Leave it waiting" />
        </FormOverlay>
    );
}
