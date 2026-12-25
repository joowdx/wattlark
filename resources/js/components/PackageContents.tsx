import { moneyText } from '@/lib/money';
import { contents, separately, soldContents } from '@/lib/packages';
import type { CatalogueItem, PackagePart, SalePart } from '@/types';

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
