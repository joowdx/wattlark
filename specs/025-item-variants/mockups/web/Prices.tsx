import { ChevronRightIcon, EllipsisIcon } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import FormOverlay from '@/components/FormOverlay';
import Named from '@/components/Named';
import PageHeader from '@/components/PageHeader';
import RetireItem from '@/components/RetireItem';
import SetupPicture from '@/components/SetupPicture';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from '@/components/ui/item';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useWide } from '@/hooks/useWide';
import { ITEM_KINDS } from '@/lib/labels';
import { cn } from '@/lib/utils';
import { ThingPicture, fullName, isLow, pesos, priceRange } from './data';
import type { Thing, Variant } from './data';
import ItemForm from './ItemForm';
import type { Preset } from './ItemForm';

/** The forms that the drawing opens by itself. */
export const FORMS: Record<string, { label: string; of?: string; preset?: Preset }> = {
    new: { label: 'New item' },
    one: { label: 'One option', of: 'spray' },
    two: { label: 'Two options', of: 'shoes' },
    sold: { label: 'Sold before', of: 'bag', preset: { options: [['Size', ['Small', 'Large']]] } },
    wrong: { label: 'Wrong name', preset: { name: 'Fabric Spray', options: [['Size', ['100 ml', '200 ml', '100 ML']]], prices: ['120.00', '', '120.00'], checked: true } },
};

type Asked = { of: Thing; variant: Variant };
type ListProps = { things: Thing[]; open: string[]; onOpen: (id: string) => void; onEdit: (t: Thing) => void; onRetire: (a: Asked) => void; onPutBack: (a: Asked) => void };

/** The price list: an item with variants is one row, which opens to them (AS1-8). */
export default function Prices({ things, onThings, form, onForm }: { things: Thing[]; onThings: (things: Thing[]) => void; form?: string; onForm: (form?: string) => void }) {
    const wide = useWide();
    const [open, setOpen] = useState(['shoes']);
    const [retiring, setRetiring] = useState<Asked>();
    const drawing = form ? FORMS[form] : undefined;
    const editing = things.find((t) => t.id === (drawing ? drawing.of : form));
    const turn = ({ of, variant }: Asked, on: boolean) => onThings(things.map((t) => (t.id === of.id ? { ...t, variants: t.variants!.map((v) => (v.values.join() === variant.values.join() ? { ...v, on } : v)) } : t)));
    const List = wide ? WideList : NarrowList;

    return (
        <>
            <PageHeader label="Setup" title="Prices" picture={<SetupPicture page="items" />}>
                <p>{things.length} items · in PHP</p>
                <p className="text-sm text-muted-foreground">What the shop sells, and for how much.</p>
            </PageHeader>
            <Button className="self-start" onClick={() => onForm('new')}>
                Add item
            </Button>
            <List
                things={things}
                open={open}
                onOpen={(id) => setOpen(open.includes(id) ? open.filter((o) => o !== id) : [...open, id])}
                onEdit={(t) => onForm(t.id)}
                onRetire={setRetiring}
                // One that never had a price gets it in the form.
                onPutBack={(a) => (a.variant.price === null ? onForm(a.of.id) : turn(a, true))}
            />
            {retiring && (
                <RetireItem
                    name={fullName(retiring.of, retiring.variant.values)}
                    onClose={() => setRetiring(undefined)}
                    onRetire={({ onSuccess, onError, onFinish }) => {
                        if (retiring.of.variants!.filter((v) => v.on).length === 1) {
                            onError({ active: 'Leave at least one variant on. To stop selling all, retire the item.' });
                        } else {
                            turn(retiring, false);
                            onSuccess();
                        }

                        onFinish();
                    }}
                />
            )}
            {form && (drawing || editing) && (
                <FormOverlay key={form} title={editing ? `Edit ${editing.name}` : 'Add item'} onClose={() => onForm()}>
                    <ItemForm item={editing} things={things} preset={drawing?.preset} onSave={(t) => onThings(editing ? things.map((x) => (x.id === t.id ? t : x)) : [...things, t])} />
                </FormOverlay>
            )}
        </>
    );
}

const variantsOf = (t: Thing) => `${t.variants!.length} variants`;
const Opener = ({ of, open, onOpen }: { of: Thing; open: boolean; onOpen: () => void }) => (
    <Button type="button" variant="ghost" size="icon" aria-expanded={open} aria-label={`Variants of ${of.name}`} onClick={onOpen}>
        <ChevronRightIcon className={cn('transition-transform', open && 'rotate-90')} />
    </Button>
);
const price = (v: Variant) => (v.price === null ? 'No price' : pesos(v.price));

function AddOns({ of, things }: { of: Thing; things: Thing[] }) {
    return (
        <ul aria-label={`Add-ons of ${of.name}`} className="mt-1.5 flex flex-wrap gap-1.5 empty:hidden">
            {of.addOns?.map((o) => (
                <li key={o.id}>
                    <Badge variant="secondary" className="gap-1.5 text-sm font-normal whitespace-normal">
                        {things.find((t) => t.id === o.id)!.name}
                        {o.notFor.length > 0 && <strong className="font-semibold text-warning">Not for {o.notFor.join(', ')}</strong>}
                    </Badge>
                </li>
            ))}
        </ul>
    );
}

function Stocked({ of, v }: { of: Thing; v: Variant }): ReactNode {
    return (
        of.kind === 'product' && (
            <>
                {v.onHand} on hand
                {v.on && isLow(v.onHand, v.low) && <span className="text-warning"> · Low</span>}
            </>
        )
    );
}

function WideList({ things, open, onOpen, onEdit, onRetire, onPutBack }: ListProps) {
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
                {things.flatMap((t) => [
                    <TableRow key={t.id} className={cn(t.variants && open.includes(t.id) && 'border-b-0')}>
                        <TableCell className="rounded-l-md whitespace-normal">
                            <div className="flex items-center gap-2">
                                <Named
                                    picture={<ThingPicture of={t} size={42} className="self-start" />}
                                    notes={
                                        <>
                                            {t.variants ? variantsOf(t) : t.onHand !== undefined && `${t.onHand} on hand`}
                                            <AddOns of={t} things={things} />
                                        </>
                                    }
                                >
                                    {t.variants ? (
                                        <span className="-my-2.5 flex items-center gap-1">
                                            {t.name}
                                            <Opener of={t} open={open.includes(t.id)} onOpen={() => onOpen(t.id)} />
                                        </span>
                                    ) : (
                                        t.name
                                    )}
                                </Named>
                            </div>
                        </TableCell>
                        <TableCell>{t.addOnOnly ? 'Add-on only' : ITEM_KINDS[t.kind]}</TableCell>
                        <TableCell className="text-right">
                            {priceRange(t)}
                            {t.unit && <span className="block text-sm text-muted-foreground">per {t.unit}</span>}
                        </TableCell>
                        <TableCell className="rounded-r-md">
                            <div className="flex justify-end gap-2">
                                <Button variant="outline" aria-label={`Edit ${t.name}`} onClick={() => onEdit(t)}>
                                    Edit
                                </Button>
                                <Button variant="outline" aria-label={`Retire ${t.name}`}>
                                    Retire
                                </Button>
                            </div>
                        </TableCell>
                    </TableRow>,
                    ...(open.includes(t.id) ? (t.variants ?? []) : []).map((v, i, all) => (
                        <TableRow key={fullName(t, v.values)} className={cn(i < all.length - 1 && 'border-b-0')}>
                            <TableCell className="rounded-l-md py-1.5 pl-16.5 whitespace-normal" colSpan={2}>
                                <span className={cn('flex flex-wrap items-center gap-x-2', !v.on && 'text-muted-foreground')}>
                                    {v.values.join(', ')}
                                    {!v.on && <Badge variant="secondary">Off</Badge>}
                                </span>
                                <span className="block text-sm text-muted-foreground empty:hidden">
                                    <Stocked of={t} v={v} />
                                </span>
                            </TableCell>
                            <TableCell className={cn('py-1.5 text-right', !v.on && 'text-muted-foreground')}>{price(v)}</TableCell>
                            <TableCell className="rounded-r-md py-1.5">
                                <div className="flex justify-end">
                                    <Button variant="outline" aria-label={`${v.on ? 'Retire' : 'Put back'} ${fullName(t, v.values)}`} onClick={() => (v.on ? onRetire : onPutBack)({ of: t, variant: v })}>
                                        {v.on ? 'Retire' : 'Put back'}
                                    </Button>
                                </div>
                            </TableCell>
                        </TableRow>
                    )),
                ])}
            </TableBody>
        </Table>
    );
}

function Actions({ name, children }: { name: string; children: ReactNode }) {
    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>
                <Button variant="ghost" size="icon" aria-label={`Actions for ${name}`}>
                    <EllipsisIcon />
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="min-w-48">
                {children}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

function NarrowList({ things, open, onOpen, onEdit, onRetire, onPutBack }: ListProps) {
    const act = 'min-h-11 text-base';

    return (
        <ItemGroup aria-label="Prices">
            {things.map((t) => (
                <div key={t.id} role="listitem">
                    <Item size="sm" className="flex-nowrap items-start gap-3 px-0 py-2">
                        <ItemMedia className="translate-y-0!">
                            <ThingPicture of={t} size={48} />
                        </ItemMedia>
                        <ItemContent className="min-w-0 gap-0.5">
                            <ItemTitle className="wrap-anywhere">{t.name}</ItemTitle>
                            <p className="font-semibold">{priceRange(t)}</p>
                            <ItemDescription>
                                {t.addOnOnly ? 'Add-on only' : ITEM_KINDS[t.kind]}
                                {t.variants ? ` · ${variantsOf(t)}` : t.onHand !== undefined && ` · ${t.onHand} on hand`}
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions className="-mr-2.5 gap-0">
                            {t.variants && <Opener of={t} open={open.includes(t.id)} onOpen={() => onOpen(t.id)} />}
                            <Actions name={t.name}>
                                <DropdownMenuItem className={act} onSelect={() => onEdit(t)}>
                                    Edit
                                </DropdownMenuItem>
                                <DropdownMenuItem className={act}>Retire</DropdownMenuItem>
                            </Actions>
                        </ItemActions>
                    </Item>
                    {t.addOns && (
                        <div className="-mt-2 pb-3 pl-15">
                            <AddOns of={t} things={things} />
                        </div>
                    )}
                    {t.variants && open.includes(t.id) && (
                        <ul aria-label={`Variants of ${t.name}`} className="mb-2 pl-15">
                            {t.variants.map((v) => (
                                <li key={v.values.join()} className="flex min-h-14 items-center gap-3 border-t py-1.5">
                                    <div className={cn('min-w-0 flex-1', !v.on && 'text-muted-foreground')}>
                                        <p className="flex flex-wrap items-center gap-x-2 wrap-anywhere">
                                            {v.values.join(', ')}
                                            {!v.on && <Badge variant="secondary">Off</Badge>}
                                        </p>
                                        <p className="text-sm text-muted-foreground empty:hidden">
                                            <Stocked of={t} v={v} />
                                        </p>
                                    </div>
                                    <span className={cn('font-semibold tabular-nums', !v.on && 'text-muted-foreground')}>{price(v)}</span>
                                    <span className="-mr-2.5">
                                        <Actions name={fullName(t, v.values)}>
                                            <DropdownMenuItem className={act} onSelect={() => (v.on ? onRetire : onPutBack)({ of: t, variant: v })}>
                                                {v.on ? 'Retire' : 'Put back'}
                                            </DropdownMenuItem>
                                        </Actions>
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </div>
            ))}
        </ItemGroup>
    );
}
