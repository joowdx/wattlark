import { useState } from 'react';
import Field from '@/components/Field';
import PackFields from '@/components/PackFields';
import type { DraftPack } from '@/lib/packs';
import type { CatalogueItem } from '@/types';

/** What only a product has: its unit, what is on the shelf when it is added, and when it is low. */
export default function StockFields({
    id,
    item,
    isSold,
    hasVariants,
    pack,
    onPack,
    errors,
}: {
    id: string;
    item?: CatalogueItem;
    /** Not one that is there for the shop alone (027 AS3-1). */
    isSold: boolean;
    /** Each has units and a low level of its own. */
    hasVariants: boolean;
    pack: DraftPack;
    onPack: (pack: DraftPack) => void;
    errors: Partial<Record<string, string>>;
}) {
    const [unit, setUnit] = useState(item?.unit ?? '');

    return (
        <>
            <div className="grid grid-cols-2 items-start gap-5 phone:gap-3.5">
                <Field
                    id={`${id}-unit`}
                    name="unit"
                    label={isSold ? 'Sold by the' : 'Counted by the'}
                    hint={
                        isSold ? 'Like sachet or bottle.' : 'Like ml or bottle.'
                    }
                    autoComplete="off"
                    value={unit}
                    onChange={(e) => setUnit(e.target.value)}
                    error={errors.unit}
                />
                {!item && !hasVariants && (
                    <Field
                        id={`${id}-opening`}
                        name="opening"
                        label="Units on the shelf now"
                        inputMode="numeric"
                        autoComplete="off"
                        defaultValue="0"
                        error={errors.opening}
                    />
                )}
                {!hasVariants && (
                    <Field
                        id={`${id}-low`}
                        name="low_stock"
                        label="Low at"
                        hint="Marked low at this many or fewer. Empty for no warning."
                        inputMode="numeric"
                        autoComplete="off"
                        defaultValue={item?.low_stock?.toString() ?? ''}
                        error={errors.low_stock}
                        className={item ? undefined : 'col-span-full'}
                    />
                )}
            </div>
            <PackFields
                id={id}
                pack={pack}
                unit={unit}
                onChange={onPack}
                error={errors.pack}
            />
        </>
    );
}
