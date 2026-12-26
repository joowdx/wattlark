import { OfferedAddOns, SoldSigns } from '@/components/AddOnSigns';
import AsksSigns from '@/components/AsksSigns';
import Named from '@/components/Named';
import PackageContents from '@/components/PackageContents';
import Picture from '@/components/Picture';
import { DayTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from '@/components/ui/table';
import { ITEM_KINDS } from '@/lib/labels';
import type { PriceListProps } from '@/lib/priceList';

/** The price list in a wide window: a column for each fact, and every button in sight. */
export default function ItemTable({
    items,
    currency,
    tz,
    busy,
    onEdit,
    onRetire,
    onPutBack,
}: PriceListProps) {
    return (
        <Table aria-label="Prices">
            <TableHeader>
                <TableRow>
                    <TableHead>Item</TableHead>
                    <TableHead>Kind</TableHead>
                    <TableHead className="text-right">Price</TableHead>
                    <TableHead>
                        <span className="sr-only">Actions</span>
                    </TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {items.map((item) => (
                    <TableRow key={item.id} id={`item-${item.id}`}>
                        <TableCell className="rounded-l-md whitespace-normal">
                            <Named
                                picture={
                                    <Picture
                                        kind={item.kind}
                                        icon={item.icon}
                                        colour={item.colour}
                                        dimmed={!item.active}
                                        size={42}
                                    />
                                }
                                notes={
                                    <>
                                        {item.parts && (
                                            <PackageContents
                                                parts={item.parts}
                                                items={items}
                                                currency={currency}
                                            />
                                        )}
                                        {item.on_hand !== null &&
                                            `${item.on_hand} on hand`}
                                        <OfferedAddOns
                                            of={item}
                                            items={items}
                                        />
                                    </>
                                }
                            >
                                <span className="flex flex-wrap items-center gap-x-2 gap-y-1 wrap-anywhere">
                                    {item.name}
                                    <SoldSigns item={item} />
                                    <AsksSigns item={item} />
                                    {!item.active && (
                                        <Badge variant="secondary">
                                            Retired
                                        </Badge>
                                    )}
                                    {item.low && (
                                        <span className="text-sm text-warning">
                                            Low
                                        </span>
                                    )}
                                </span>
                            </Named>
                        </TableCell>
                        <TableCell>{ITEM_KINDS[item.kind]}</TableCell>
                        <TableCell className="text-right">
                            {item.price.text}
                            <span className="block text-sm text-muted-foreground">
                                {item.unit && `per ${item.unit}, `}since{' '}
                                <DayTime ms={item.price_from_ms} tz={tz} />
                            </span>
                        </TableCell>
                        <TableCell className="rounded-r-md">
                            <div className="flex justify-end gap-2">
                                <Button
                                    variant="outline"
                                    aria-label={`Edit ${item.name}`}
                                    onClick={() => onEdit(item)}
                                >
                                    Edit
                                </Button>
                                {item.active ? (
                                    <Button
                                        variant="outline"
                                        aria-label={`Retire ${item.name}`}
                                        onClick={() => onRetire(item)}
                                    >
                                        Retire
                                    </Button>
                                ) : (
                                    <Button
                                        variant="outline"
                                        aria-label={`Put back ${item.name}`}
                                        disabled={busy !== null}
                                        aria-busy={
                                            busy === item.id || undefined
                                        }
                                        onClick={() => onPutBack(item)}
                                    >
                                        {busy === item.id
                                            ? 'Restoring…'
                                            : 'Put back'}
                                    </Button>
                                )}
                            </div>
                        </TableCell>
                    </TableRow>
                ))}
            </TableBody>
        </Table>
    );
}
