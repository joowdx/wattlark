import { useState } from 'react';
import ItemCards from '@/components/ItemCards';
import FoundItems from '@/components/pick/FoundItems';
import ItemSearch from '@/components/pick/ItemSearch';
import { searchItems } from '@/lib/itemSearch';
import type { Family } from '@/lib/variants';
import type { CounterItem } from '@/types';

/** What the shop sells: cards to tap, or what the search finds (025 AS2-7). */
export default function SaleItems({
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
    /** The units of all of `items` that are in the sale. */
    picked: (...items: CounterItem[]) => number;
    canAdd: (item: CounterItem) => boolean;
    onPick: (item: CounterItem) => void;
}) {
    const [typed, setTyped] = useState('');
    const found = searchItems(items, typed);

    return (
        <div className="flex min-w-0 flex-col gap-4">
            <ItemSearch value={typed} onChange={setTyped} />
            {found ? (
                <FoundItems
                    items={found}
                    typed={typed}
                    left={left}
                    picked={picked}
                    canAdd={canAdd}
                    onPick={onPick}
                />
            ) : (
                <ItemCards
                    items={items}
                    families={families}
                    currency={currency}
                    left={left}
                    picked={picked}
                    canAdd={canAdd}
                    onPick={onPick}
                />
            )}
        </div>
    );
}
