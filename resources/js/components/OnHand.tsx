import type { CounterItem } from '@/types';

/** The units of a product, louder when they are few; nothing for what has none. */
export default function OnHand({ item }: { item: CounterItem }) {
    if (item.on_hand === null) {
        return null;
    }

    if (item.on_hand <= 0) {
        return (
            <span className="text-sm font-semibold text-warning">
                None on hand
            </span>
        );
    }

    return item.low ? (
        <span className="text-sm font-semibold text-warning">
            {`Low · ${item.on_hand} left`}
        </span>
    ) : (
        <span className="text-sm text-muted-foreground">
            {item.on_hand} on hand
        </span>
    );
}
