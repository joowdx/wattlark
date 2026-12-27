import ChoicePick from '@/components/pick/ChoicePick';
import { erasedByPick } from '@/lib/erasing';
import { namedAsPicks } from '@/lib/families';
import { moneyText } from '@/lib/money';
import {
    contents,
    isChoice,
    partsSold,
    separately,
    shortContents,
    soldContents,
} from '@/lib/packages';
import type { CounterLine } from '@/lib/saleLines';
import type { Family } from '@/lib/variants';
import type {
    CatalogueItem,
    CounterItem,
    PackagePart,
    SalePart,
} from '@/types';

/** What is in a package and what that costs separately, under its name on Prices. */
export default function PackageContents({
    parts,
    items,
    currency,
}: {
    parts: PackagePart[];
    /** The whole price list, retired items too. */
    items: CatalogueItem[];
    currency: string;
}) {
    return (
        <>
            <span className="wrap-anywhere">{contents(parts, items)}</span>
            <span>
                {moneyText(separately(parts, items), currency)} separately
            </span>
        </>
    );
}

/** What was in one package, under its line where a sale is listed; nothing for any other item. */
export function SoldContents({
    parts,
}: {
    parts: Pick<SalePart, 'item_name' | 'quantity'>[];
}) {
    return (
        parts.length > 0 && (
            <span className="block pl-5 wrap-anywhere text-muted-foreground">
                {soldContents(parts)}
            </span>
        )
    );
}

/** What is in one package of a sale being rung up: its fixed parts as text, and a button for each choice. */
export function PickedContents({
    line,
    of,
    parts,
    items,
    families,
    canPick,
    onPick,
    onErase,
}: {
    line: CounterLine;
    /** The package. */
    of: CounterItem;
    parts: PackagePart[];
    items: CounterItem[];
    families: Family[];
    canPick: (at: number, item: string) => boolean;
    onPick: (at: number, item: string) => void;
    /** Erases the photos of the single items with these keys. */
    onErase: (keys: string[]) => void;
}) {
    const fixed = parts.filter((part) => !isChoice(part));

    return (
        <>
            <p className="text-sm wrap-anywhere text-muted-foreground empty:hidden">
                {shortContents(partsSold(fixed, []), items)}
            </p>
            {parts.filter(isChoice).map((choice, at) => (
                <ChoicePick
                    key={at}
                    within={of}
                    name={choice.name}
                    items={namedAsPicks(
                        items.filter(({ id }) => choice.items.includes(id)),
                        families,
                    )}
                    picked={line.picks[at]}
                    canPick={(item) => canPick(at, item)}
                    erasedBy={(id) =>
                        erasedByPick(
                            line,
                            at,
                            items.find((item) => item.id === id),
                        )
                    }
                    onPick={(item) => onPick(at, item)}
                    onErase={onErase}
                />
            ))}
        </>
    );
}
