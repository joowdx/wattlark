import { Fragment } from 'react';
import { OfferedAddOns, SoldSigns } from '@/components/AddOnSigns';
import AsksSigns from '@/components/AsksSigns';
import Named from '@/components/Named';
import PackageContents from '@/components/PackageContents';
import Picture from '@/components/Picture';
import RetireButton from '@/components/RetireButton';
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
import UsesLines from '@/components/uses/UsesLines';
import { Opener } from '@/components/variants/VariantSigns';
import VariantTableRows from '@/components/variants/VariantTableRows';
import { ITEM_KINDS } from '@/lib/labels';
import { queueText, underName, usingRows } from '@/lib/priceList';
import type { PriceListProps, PriceRow } from '@/lib/priceList';
import { usersText } from '@/lib/usesText';
import { cn } from '@/lib/utils';

/** The price list in a wide window: a column for each fact, and every button in sight. */
export default function ItemTable({ label, rows, ...list }: PriceListProps) {
    const priced = rows.some(({ price }) => price !== null);

    return (
        <Table aria-label={label}>
            <TableHeader>
                <TableRow>
                    <TableHead>Item</TableHead>
                    <TableHead>Kind</TableHead>
                    <TableHead className="text-right">
                        {priced ? 'Price' : 'Used by'}
                    </TableHead>
                    <TableHead>
                        <span className="sr-only">Actions</span>
                    </TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {rows.map((row) => (
                    <Fragment key={row.id}>
                        <ItemRow {...list} of={row} />
                        {list.open.includes(row.id) && (
                            <VariantTableRows {...list} of={row} />
                        )}
                    </Fragment>
                ))}
            </TableBody>
        </Table>
    );
}

function ItemRow({
    of,
    items,
    queues,
    currency,
    tz,
    open,
    onOpen,
    ...actions
}: { of: PriceRow } & Omit<PriceListProps, 'label' | 'rows'>) {
    const { id, item, family } = of;
    const isOpen = open.includes(id);

    return (
        <TableRow
            id={`item-${id}`}
            className={cn(family && isOpen && 'border-b-0')}
        >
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
                            {underName(of)}
                            {queueText(of, queues) && (
                                <span>{queueText(of, queues)}</span>
                            )}
                            <UsesLines rows={usingRows(of)} items={items} />
                            <OfferedAddOns
                                of={item}
                                items={items}
                                family={family}
                            />
                        </>
                    }
                >
                    <span className="flex flex-wrap items-center gap-x-2 gap-y-1 wrap-anywhere">
                        {of.name}
                        {family && (
                            <span className="-my-2.5 -ml-1">
                                <Opener of={of} open={isOpen} onOpen={onOpen} />
                            </span>
                        )}
                        <SoldSigns item={item} />
                        <AsksSigns item={item} />
                        {!item.active && (
                            <Badge variant="secondary">Retired</Badge>
                        )}
                        {item.low && (
                            <span className="text-sm text-warning">Low</span>
                        )}
                    </span>
                </Named>
            </TableCell>
            <TableCell>{ITEM_KINDS[item.kind]}</TableCell>
            <TableCell className="text-right">
                {of.price ? (
                    <>
                        {of.price}
                        <span className="block text-sm text-muted-foreground">
                            {item.unit && `per ${item.unit}`}
                            {/* Each variant has a price of its own time. */}
                            {!family && (
                                <>
                                    {item.unit && ', '}since{' '}
                                    <DayTime ms={item.price_from_ms} tz={tz} />
                                </>
                            )}
                        </span>
                    </>
                ) : (
                    usersText(item.used_by ?? [])
                )}
            </TableCell>
            <TableCell className="rounded-r-md">
                <div className="flex justify-end gap-2">
                    <Button
                        variant="outline"
                        aria-label={`Edit ${of.name}`}
                        onClick={() => actions.onEdit(item)}
                    >
                        Edit
                    </Button>
                    <RetireButton {...actions} of={of} row={of} />
                </div>
            </TableCell>
        </TableRow>
    );
}
