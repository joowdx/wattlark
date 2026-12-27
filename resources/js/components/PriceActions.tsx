import { EllipsisIcon } from 'lucide-react';
import { DayTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import type { Priced, PriceListProps, PriceRow } from '@/lib/priceList';

/** The buttons of an item or of one of its variants, in a menu. */
export default function PriceActions({
    of,
    row,
    tz,
    busy,
    onEdit,
    onRetire,
    onPutBack,
    onDelete,
}: {
    of: Priced;
    /** The row it is in: one that never had a price gets it in the form of its item. */
    row: PriceRow;
} & Pick<
    PriceListProps,
    'tz' | 'busy' | 'onEdit' | 'onRetire' | 'onPutBack' | 'onDelete'
>) {
    const { item } = of;
    const deletable = of === row && row.deletable;

    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>
                <Button
                    variant="ghost"
                    size="icon"
                    aria-label={`Actions for ${of.name}`}
                    disabled={busy === of.id}
                    aria-busy={busy === of.id || undefined}
                >
                    <EllipsisIcon />
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="min-w-48">
                {item?.price && !of.family && (
                    <DropdownMenuLabel className="font-normal text-muted-foreground">
                        {item.price.text} since{' '}
                        <DayTime ms={item.price_from_ms} tz={tz} />
                    </DropdownMenuLabel>
                )}
                <DropdownMenuGroup>
                    {of === row && (
                        <DropdownMenuItem
                            className="min-h-11 text-base"
                            onSelect={() => onEdit(row.item)}
                        >
                            Edit
                        </DropdownMenuItem>
                    )}
                    {!(deletable && item?.active) && (
                        <DropdownMenuItem
                            className="min-h-11 text-base"
                            onSelect={() =>
                                item?.active
                                    ? onRetire(of)
                                    : item
                                      ? onPutBack(of)
                                      : onEdit(row.item)
                            }
                        >
                            {item?.active ? 'Retire' : 'Put back'}
                        </DropdownMenuItem>
                    )}
                    {deletable && (
                        <DropdownMenuItem
                            className="min-h-11 text-base"
                            onSelect={() => onDelete(row)}
                        >
                            Delete
                        </DropdownMenuItem>
                    )}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
