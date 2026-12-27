import LeaveOutThere from '@/components/uses/LeaveOutThere';
import PackageUses from '@/components/uses/PackageUses';
import UsesField from '@/components/uses/UsesField';
import type { Supplies } from '@/hooks/useSupplies';
import type { VariantRow } from '@/lib/usesForm';
import type { CatalogueItem, PackagePart } from '@/types';

/** What an item uses each time it is sold, or for a package what its parts do. */
export default function ItemUses({
    id,
    supplies,
    parts,
    variants,
    rows,
    items,
    onSaveAndOpen,
    errors,
}: {
    id: string;
    supplies: Supplies;
    /** Of a package, as they are in the form now. */
    parts?: PackagePart[];
    variants: VariantRow[];
    /** The item in the price list, one row for each variant; none while it is being added. */
    rows: CatalogueItem[];
    /** The whole price list. */
    items: CatalogueItem[];
    onSaveAndOpen: (box: CatalogueItem) => void;
    errors: Partial<Record<string, string>>;
}) {
    if (parts) {
        return (
            <PackageUses
                id={id}
                parts={parts}
                items={items}
                leftOut={supplies.leftOut}
                onChange={supplies.setLeftOut}
            />
        );
    }

    return (
        <>
            <UsesField
                id={id}
                items={items}
                uses={supplies.uses}
                variants={variants}
                onChange={supplies.setUses}
                sent={supplies.sent}
                errors={errors}
            />
            <LeaveOutThere
                rows={rows}
                uses={supplies.uses}
                items={items}
                onSaveAndOpen={onSaveAndOpen}
            />
        </>
    );
}
