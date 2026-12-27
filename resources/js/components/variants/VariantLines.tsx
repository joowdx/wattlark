import PriceActions from '@/components/PriceActions';
import { VariantName, variantPrice } from '@/components/variants/VariantSigns';
import type { PriceListProps, PriceRow } from '@/lib/priceList';
import { cn } from '@/lib/utils';

/** The variants of an item, under its line in a narrow window. */
export default function VariantLines({
    of,
    ...actions
}: { of: PriceRow } & Pick<
    PriceListProps,
    'tz' | 'busy' | 'onEdit' | 'onRetire' | 'onPutBack' | 'onDelete'
>) {
    return (
        <ul aria-label={`Variants of ${of.name}`} className="mb-2 pl-15">
            {of.variants.map((variant) => (
                <li
                    key={variant.id}
                    id={`item-${variant.id}`}
                    className="flex min-h-14 items-center gap-3 border-t py-1.5"
                >
                    <div className="min-w-0 flex-1">
                        <VariantName of={variant} />
                    </div>
                    <span
                        className={cn(
                            'font-semibold tabular-nums',
                            !variant.item?.active && 'text-muted-foreground',
                        )}
                    >
                        {variantPrice(variant, of)}
                    </span>
                    <span className="-mr-2.5">
                        <PriceActions {...actions} of={variant} row={of} />
                    </span>
                </li>
            ))}
        </ul>
    );
}
