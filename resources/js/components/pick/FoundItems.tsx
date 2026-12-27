import OnHand from '@/components/OnHand';
import Picture from '@/components/Picture';
import { Button } from '@/components/ui/button';
import type { CounterItem } from '@/types';

/** What the search found, a row each; one tap adds one, also of a variant (025 AS2-7). */
export default function FoundItems({
    items,
    typed,
    left,
    picked,
    canAdd,
    onPick,
}: {
    items: CounterItem[];
    typed: string;
    /** What the sale leaves of it; null for what has no units to count. */
    left: (item: CounterItem) => number | null;
    picked: (item: CounterItem) => number;
    canAdd: (item: CounterItem) => boolean;
    onPick: (item: CounterItem) => void;
}) {
    if (items.length === 0) {
        return (
            <p
                role="status"
                className="py-2 wrap-anywhere text-muted-foreground"
            >
                Nothing found for “{typed.trim()}”.
            </p>
        );
    }

    return (
        <ul
            aria-label="Found"
            className="flex flex-col gap-1 min-[821px]:-mx-3"
        >
            {items.map((item) => {
                const count = picked(item);

                return (
                    <li key={item.id}>
                        <Button
                            type="button"
                            variant="ghost"
                            disabled={!canAdd(item)}
                            onClick={() => onPick(item)}
                            className="h-auto min-h-16 w-full justify-start gap-3 rounded-lg px-3 py-2 text-left font-normal whitespace-normal hover:bg-muted active:bg-accent phone:px-0"
                        >
                            <Picture
                                kind={item.kind}
                                icon={item.icon}
                                colour={item.colour}
                                size={48}
                            />
                            <span className="min-w-0 flex-1">
                                <span className="block font-bold wrap-anywhere">
                                    {item.name}
                                </span>
                                <OnHand left={left(item)} low={item.low} />
                            </span>
                            {count > 0 && (
                                <span className="grid h-7.5 min-w-7.5 place-items-center rounded-full bg-primary px-1.5 font-bold text-primary-foreground">
                                    {count}
                                    <span className="sr-only">
                                        {' '}
                                        in this sale
                                    </span>
                                </span>
                            )}
                            <span className="font-semibold tabular-nums">
                                {item.price.text}
                            </span>
                        </Button>
                    </li>
                );
            })}
        </ul>
    );
}
