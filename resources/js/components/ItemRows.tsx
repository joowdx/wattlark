import { OfferedAddOns, SoldSigns } from '@/components/AddOnSigns';
import AsksSigns from '@/components/AsksSigns';
import PackageContents from '@/components/PackageContents';
import Picture from '@/components/Picture';
import PriceActions from '@/components/PriceActions';
import {
    Item,
    ItemActions,
    ItemContent,
    ItemDescription,
    ItemGroup,
    ItemMedia,
    ItemTitle,
} from '@/components/ui/item';
import UsesLines from '@/components/uses/UsesLines';
import VariantLines from '@/components/variants/VariantLines';
import { Opener } from '@/components/variants/VariantSigns';
import { ITEM_KINDS } from '@/lib/labels';
import { queueText, underName, usingRows } from '@/lib/priceList';
import type { PriceListProps, PriceRow } from '@/lib/priceList';
import { usersText } from '@/lib/usesText';
import type { CatalogueItem } from '@/types';

/** The price list in a narrow window: one line for each item, its buttons in a menu. */
export default function ItemRows({ label, rows, ...list }: PriceListProps) {
    return (
        <ItemGroup aria-label={label}>
            {rows.map((row) => (
                <div key={row.id} id={`item-${row.id}`} role="listitem">
                    <ItemLine {...list} of={row} />
                    {row.family && list.open.includes(row.id) && (
                        <VariantLines {...list} of={row} />
                    )}
                </div>
            ))}
        </ItemGroup>
    );
}

function ItemLine({
    of,
    items,
    queues,
    currency,
    open,
    onOpen,
    ...actions
}: { of: PriceRow } & Omit<PriceListProps, 'label' | 'rows'>) {
    const { id, item, family } = of;
    const under = underName(of);
    const queue = queueText(of, queues);

    return (
        <Item size="sm" className="flex-nowrap items-start gap-3 px-0 py-2">
            <ItemMedia className="translate-y-0!">
                <Picture
                    kind={item.kind}
                    icon={item.icon}
                    colour={item.colour}
                    dimmed={!item.active}
                    size={48}
                />
            </ItemMedia>
            <ItemContent className="min-w-0 gap-0.5">
                <ItemTitle className="wrap-anywhere">{of.name}</ItemTitle>
                {/* The range of prices is too wide for beside the name. */}
                {family && of.price && (
                    <p className="font-semibold">
                        {of.price} <Unit of={item} />
                    </p>
                )}
                <ItemDescription>
                    {!item.active && 'Retired · '}
                    {of.price
                        ? ITEM_KINDS[item.kind]
                        : usersText(item.used_by ?? [])}
                    {under && ` · ${under}`}
                    {item.low && <span className="text-warning"> · Low</span>}
                </ItemDescription>
                {queue && <ItemDescription>{queue}</ItemDescription>}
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
                <UsesLines rows={usingRows(of)} items={items} />
                <OfferedAddOns of={item} items={items} family={family} />
            </ItemContent>
            {!family && of.price && (
                <ItemContent className="flex-none gap-0.5 text-right">
                    <span className="text-base font-semibold">{of.price}</span>
                    <Unit of={item} />
                </ItemContent>
            )}
            <ItemActions className="-mr-2.5 gap-0">
                {family && (
                    <Opener of={of} open={open.includes(id)} onOpen={onOpen} />
                )}
                <PriceActions {...actions} of={of} row={of} />
            </ItemActions>
        </Item>
    );
}

const Unit = ({ of: { unit } }: { of: CatalogueItem }) =>
    unit && (
        <span className="text-sm font-normal text-muted-foreground">
            per {unit}
        </span>
    );
