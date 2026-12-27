import RetireButton from '@/components/RetireButton';
import { TableCell, TableRow } from '@/components/ui/table';
import { VariantName, variantPrice } from '@/components/variants/VariantSigns';
import type { PriceListProps, PriceRow } from '@/lib/priceList';
import { cn } from '@/lib/utils';

/** The variants of an item, under its row of the table. */
export default function VariantTableRows({
    of,
    ...actions
}: { of: PriceRow } & Pick<
    PriceListProps,
    'busy' | 'onEdit' | 'onRetire' | 'onPutBack' | 'onDelete'
>) {
    return of.variants.map((variant, i) => (
        <TableRow
            key={variant.id}
            id={`item-${variant.id}`}
            className={cn(i < of.variants.length - 1 && 'border-b-0')}
        >
            <TableCell
                className="rounded-l-md py-1.5 pl-16.5 whitespace-normal"
                colSpan={2}
            >
                <VariantName of={variant} />
            </TableCell>
            <TableCell
                className={cn(
                    'py-1.5 text-right',
                    !variant.item?.active && 'text-muted-foreground',
                )}
            >
                {variantPrice(variant, of)}
            </TableCell>
            <TableCell className="rounded-r-md py-1.5">
                <div className="flex justify-end">
                    <RetireButton {...actions} of={variant} row={of} />
                </div>
            </TableCell>
        </TableRow>
    ));
}
