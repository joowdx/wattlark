import { ChevronRightIcon } from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import type { PriceRow, VariantRow } from '@/lib/priceList';
import { cn } from '@/lib/utils';

// What both shapes of the price list say of the variants of an item (025 AS1-8).

/** Shows the variants under the row of their item, or hides them. */
export function Opener({
    of,
    open,
    onOpen,
}: {
    of: PriceRow;
    open: boolean;
    onOpen: (id: string) => void;
}) {
    return (
        <Button
            type="button"
            variant="ghost"
            size="icon"
            aria-expanded={open}
            aria-label={`Variants of ${of.name}`}
            onClick={() => onOpen(of.id)}
        >
            <ChevronRightIcon
                className={cn('transition-transform', open && 'rotate-90')}
            />
        </Button>
    );
}

/** Its values, whether it is off, and its units on hand. */
export function VariantName({ of: { label, item } }: { of: VariantRow }) {
    return (
        <>
            <span
                className={cn(
                    'flex flex-wrap items-center gap-x-2 wrap-anywhere',
                    !item?.active && 'text-muted-foreground',
                )}
            >
                {label}
                {!item?.active && <Badge variant="secondary">Off</Badge>}
            </span>
            {item && item.on_hand !== null && (
                <span className="block text-sm text-muted-foreground">
                    {item.on_hand} on hand
                    {item.active && item.low && (
                        <span className="text-warning"> · Low</span>
                    )}
                </span>
            )}
        </>
    );
}

export const variantPrice = ({ item }: VariantRow) =>
    item?.price.text ?? 'No price';
