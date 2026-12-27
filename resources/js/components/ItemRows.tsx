import { EllipsisIcon } from 'lucide-react';
import { OfferedAddOns, SoldSigns } from '@/components/AddOnSigns';
import AsksSigns from '@/components/AsksSigns';
import PackageContents from '@/components/PackageContents';
import Picture from '@/components/Picture';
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
import {
    Item,
    ItemActions,
    ItemContent,
    ItemDescription,
    ItemGroup,
    ItemMedia,
    ItemTitle,
} from '@/components/ui/item';
import { ITEM_KINDS } from '@/lib/labels';
import type { PriceListProps } from '@/lib/priceList';

/** The price list in a narrow window: one line for each item, its buttons in a menu. */
export default function ItemRows({
    items,
    currency,
    tz,
    busy,
    onEdit,
    onRetire,
    onPutBack,
}: PriceListProps) {
    return (
        <ItemGroup aria-label="Prices">
            {items.map((item) => (
                <Item
                    key={item.id}
                    id={`item-${item.id}`}
                    role="listitem"
                    size="sm"
                    className="flex-nowrap gap-3 px-0 py-2"
                >
                    <ItemMedia className="translate-y-0! self-center!">
                        <Picture
                            kind={item.kind}
                            icon={item.icon}
                            colour={item.colour}
                            dimmed={!item.active}
                            size={48}
                        />
                    </ItemMedia>
                    <ItemContent className="min-w-0 gap-0.5">
                        <ItemTitle className="wrap-anywhere">
                            {item.name}
                        </ItemTitle>
                        <ItemDescription>
                            {!item.active && 'Retired · '}
                            {ITEM_KINDS[item.kind]}
                            {item.on_hand !== null &&
                                ` · ${item.on_hand} on hand`}
                            {item.low && (
                                <span className="text-warning"> · Low</span>
                            )}
                        </ItemDescription>
                        <div className="flex flex-wrap gap-1.5 empty:hidden">
                            <SoldSigns item={item} />
                            <AsksSigns item={item} />
                        </div>
                        {item.parts && (
                            <div className="flex flex-col gap-0.5 text-sm text-muted-foreground">
                                <PackageContents
                                    parts={item.parts}
                                    items={items}
                                    currency={currency}
                                />
                            </div>
                        )}
                        <OfferedAddOns of={item} items={items} />
                    </ItemContent>
                    <ItemContent className="gap-0.5 text-right">
                        <span className="text-base font-semibold">
                            {item.price.text}
                        </span>
                        {item.unit && (
                            <span className="text-sm text-muted-foreground">
                                per {item.unit}
                            </span>
                        )}
                    </ItemContent>
                    <ItemActions className="-mr-2.5">
                        <DropdownMenu>
                            <DropdownMenuTrigger asChild>
                                <Button
                                    variant="ghost"
                                    size="icon"
                                    aria-label={`Actions for ${item.name}`}
                                    disabled={busy === item.id}
                                    aria-busy={busy === item.id || undefined}
                                >
                                    <EllipsisIcon />
                                </Button>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent
                                align="end"
                                className="min-w-48"
                            >
                                <DropdownMenuLabel className="font-normal text-muted-foreground">
                                    {item.price.text} since{' '}
                                    <DayTime ms={item.price_from_ms} tz={tz} />
                                </DropdownMenuLabel>
                                <DropdownMenuGroup>
                                    <DropdownMenuItem
                                        className="min-h-11 text-base"
                                        onSelect={() => onEdit(item)}
                                    >
                                        Edit
                                    </DropdownMenuItem>
                                    <DropdownMenuItem
                                        className="min-h-11 text-base"
                                        onSelect={() =>
                                            item.active
                                                ? onRetire(item)
                                                : onPutBack(item)
                                        }
                                    >
                                        {item.active ? 'Retire' : 'Put back'}
                                    </DropdownMenuItem>
                                </DropdownMenuGroup>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </ItemActions>
                </Item>
            ))}
        </ItemGroup>
    );
}
