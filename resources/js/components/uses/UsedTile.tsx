import { ChevronDownIcon } from 'lucide-react';
import Picture from '@/components/Picture';
import StatTile from '@/components/StatTile';
import { Button } from '@/components/ui/button';
import {
    CollapsibleContent,
    CollapsibleTrigger,
} from '@/components/ui/collapsible';
import {
    Item,
    ItemActions,
    ItemContent,
    ItemDescription,
    ItemGroup,
    ItemMedia,
    ItemTitle,
} from '@/components/ui/item';
import { amountText } from '@/lib/packs';
import type { StockUse } from '@/types';

/**
 * The units of a product that were used, which open to each service (027 AS5-1, AS5-2). It goes in a
 * `<dl>` of tiles that lies in a `Collapsible`.
 */
export default function UsedTile({
    units,
    used,
    unit,
    shown,
    onShow,
}: {
    /** The change to the stock: 0 or below. */
    units: number;
    used: StockUse[];
    unit: string | null;
    /** The id of the item whose entries are shown; null while all are. */
    shown: string | null;
    onShow: (item_id: string | null) => void;
}) {
    return (
        <>
            <StatTile label="Used" value={amountText(units, null)}>
                {used.length > 0 && (
                    <dd>
                        <CollapsibleTrigger asChild>
                            <Button
                                type="button"
                                variant="ghost"
                                className="group -mb-2 -ml-2.5 gap-1 px-2.5 text-sm font-normal"
                            >
                                By service
                                <ChevronDownIcon className="group-data-[state=open]:rotate-180" />
                            </Button>
                        </CollapsibleTrigger>
                    </dd>
                )}
            </StatTile>
            {used.length > 0 && (
                <CollapsibleContent className="col-span-full min-[821px]:order-last">
                    <dt className="sr-only">Used by service</dt>
                    <dd>
                        <ItemGroup
                            aria-label="Used by service"
                            className="gap-0 rounded-lg bg-muted px-4 py-2"
                        >
                            {used.map((use) => (
                                <ServiceRow
                                    key={use.item_id}
                                    use={use}
                                    unit={unit}
                                    shown={shown === use.item_id}
                                    onShow={onShow}
                                />
                            ))}
                        </ItemGroup>
                    </dd>
                </CollapsibleContent>
            )}
        </>
    );
}

function ServiceRow({
    use: { item_id, name, units, put_back, kind, icon, colour },
    unit,
    shown,
    onShow,
}: {
    use: StockUse;
    unit: string | null;
    shown: boolean;
    onShow: (item_id: string | null) => void;
}) {
    return (
        <Item role="listitem" size="sm" className="flex-nowrap gap-3 px-0 py-2">
            {kind && (
                <ItemMedia className="translate-y-0! self-center!">
                    <Picture
                        kind={kind}
                        icon={icon}
                        colour={colour}
                        size={44}
                    />
                </ItemMedia>
            )}
            <ItemContent className="min-w-0 gap-0.5">
                <ItemTitle className="wrap-anywhere">{name}</ItemTitle>
                <ItemDescription className="line-clamp-none">
                    {amountText(units, unit)}
                    {put_back > 0 && `, ${amountText(put_back, null)} put back`}
                </ItemDescription>
            </ItemContent>
            <ItemActions>
                <Button
                    type="button"
                    variant="outline"
                    aria-pressed={shown}
                    aria-label={`Entries of ${name}`}
                    onClick={() => onShow(shown ? null : item_id)}
                >
                    Entries
                </Button>
            </ItemActions>
        </Item>
    );
}
