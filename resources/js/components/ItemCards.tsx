import type { ComponentProps, ReactNode } from 'react';
import OnHand from '@/components/OnHand';
import VariantPick from '@/components/pick/VariantPick';
import Picture from '@/components/Picture';
import { Button } from '@/components/ui/button';
import { priceRange, sellCards } from '@/lib/families';
import type { SellCard } from '@/lib/families';
import { partsSold, shortContents, usualPicks } from '@/lib/packages';
import type { Family } from '@/lib/variants';
import type { CounterItem } from '@/types';

/**
 * What the shop sells, each a card to tap, unless no more of it `canAdd`; `picked` counts the units
 * already in the sale. An item with variants is one card, which opens them (025 AS2-1).
 */
export default function ItemCards({
    items,
    families,
    currency,
    left,
    picked,
    canAdd,
    onPick,
}: {
    items: CounterItem[];
    families: Family[];
    currency: string;
    /** What the sale leaves of it; null for what has no units to count. */
    left: (item: CounterItem) => number | null;
    picked: (...items: CounterItem[]) => number;
    canAdd: (item: CounterItem) => boolean;
    onPick: (item: CounterItem) => void;
}) {
    return (
        <section
            aria-label="Items"
            className="grid min-w-0 grid-cols-[repeat(auto-fill,minmax(min(100%,10.5rem),1fr))] gap-1 min-[821px]:-mx-3 phone:grid-cols-2"
        >
            {sellCards(items, families).map((card) => {
                const { id, family } = card;
                const [item] = card.items;
                const count = picked(...card.items);

                return family ? (
                    <VariantPick
                        key={id}
                        trigger={<Card card={card} count={count} />}
                        family={family}
                        variants={card.items}
                        currency={currency}
                        left={left}
                        fits={canAdd}
                        onPick={onPick}
                    />
                ) : (
                    <Card
                        key={id}
                        card={card}
                        count={count}
                        disabled={!canAdd(item)}
                        onClick={() => onPick(item)}
                    >
                        {item.parts && (
                            <span className="line-clamp-2 text-sm wrap-anywhere text-muted-foreground">
                                {shortContents(
                                    partsSold(
                                        item.parts,
                                        usualPicks(item.parts),
                                    ),
                                    items,
                                )}
                            </span>
                        )}
                        <OnHand left={left(item)} low={item.low} />
                    </Card>
                );
            })}
        </section>
    );
}

function Card({
    card: { name, items },
    count,
    children,
    ...button
}: {
    card: SellCard;
    /** The units in the sale. */
    count: number;
    children?: ReactNode;
} & ComponentProps<typeof Button>) {
    const [{ kind, icon, colour }] = items;

    return (
        <Button
            {...button}
            type="button"
            variant="ghost"
            className="relative flex-col items-start justify-start gap-0 rounded-lg p-3 text-left font-normal whitespace-normal hover:bg-muted active:bg-accent phone:p-2"
        >
            <Picture
                kind={kind}
                icon={icon}
                colour={colour}
                className="mb-2.5 w-full shadow-[0_8px_24px_rgba(0,0,0,.4)]"
            />
            <span className="font-bold wrap-anywhere">{name}</span>
            <span className="text-sm text-muted-foreground">
                {priceRange(items)}
            </span>
            {children}
            {count > 0 && (
                <span className="absolute top-5 right-5 grid h-7.5 min-w-7.5 place-items-center rounded-full bg-primary px-1.5 font-bold text-primary-foreground shadow-lg">
                    {count}
                    <span className="sr-only"> in this sale</span>
                </span>
            )}
        </Button>
    );
}
