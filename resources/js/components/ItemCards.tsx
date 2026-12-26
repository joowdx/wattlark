import Picture from '@/components/Picture';
import { Button } from '@/components/ui/button';
import { partsSold, shortContents, usualPicks } from '@/lib/packages';
import type { CounterItem } from '@/types';

/** What the shop sells, each a card to tap, unless no more of it `canAdd`; `picked` counts the units already in the sale. */
export default function ItemCards({
    items,
    picked,
    canAdd,
    onPick,
}: {
    items: CounterItem[];
    picked: (item: CounterItem) => number;
    canAdd: (item: CounterItem) => boolean;
    onPick: (item: CounterItem) => void;
}) {
    return (
        <section
            aria-label="Items"
            className="grid min-w-0 grid-cols-[repeat(auto-fill,minmax(min(100%,10.5rem),1fr))] gap-1 min-[821px]:-mx-3 phone:grid-cols-2"
        >
            {items.map((item) => (
                <Button
                    key={item.id}
                    type="button"
                    variant="ghost"
                    disabled={!canAdd(item)}
                    onClick={() => onPick(item)}
                    className="relative flex-col items-start justify-start gap-0 rounded-lg p-3 text-left font-normal whitespace-normal hover:bg-muted active:bg-accent phone:p-2"
                >
                    <Picture
                        kind={item.kind}
                        icon={item.icon}
                        colour={item.colour}
                        className="mb-2.5 w-full shadow-[0_8px_24px_rgba(0,0,0,.4)]"
                    />
                    <span className="font-bold wrap-anywhere">{item.name}</span>
                    <span className="text-sm text-muted-foreground">
                        {item.price.text}
                    </span>
                    {item.parts && (
                        <span className="line-clamp-2 text-sm wrap-anywhere text-muted-foreground">
                            {shortContents(
                                partsSold(item.parts, usualPicks(item.parts)),
                                items,
                            )}
                        </span>
                    )}
                    <OnHand item={item} />
                    <Count of={picked(item)} />
                </Button>
            ))}
        </section>
    );
}

function OnHand({ item }: { item: CounterItem }) {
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

function Count({ of }: { of: number }) {
    return of > 0 ? (
        <span className="absolute top-5 right-5 grid h-7.5 min-w-7.5 place-items-center rounded-full bg-primary px-1.5 font-bold text-primary-foreground shadow-lg">
            {of}
            <span className="sr-only"> in this sale</span>
        </span>
    ) : null;
}
