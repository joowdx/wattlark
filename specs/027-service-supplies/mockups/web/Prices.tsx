import { EllipsisIcon } from 'lucide-react';
import { useState } from 'react';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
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
import {
    ITEMS,
    ThingPicture,
    amountText,
    isSold,
    listed,
    priceRange,
    save,
    soldAs,
    thing,
    units,
    usersOf,
} from './data';
import type { Thing } from './data';
import ItemForm from './ItemForm';

const KINDS: Record<Thing['kind'], string> = {
    washer: 'washing',
    dryer: 'drying',
    service: 'service',
    product: 'product',
    package: 'package',
};
const WAYS = {
    own: undefined,
    add_on: 'add-on only',
    choice: 'choice only',
    not_sold: undefined,
};

/** The price list, with what each item uses, and at its end what the shop only uses (027 US1, US3). */
export default function Prices({ id }: { id?: string }) {
    const [editing, setEditing] = useState(id && thing(id) ? id : undefined);
    const [retiring, setRetiring] = useState<Thing>();
    const row = (t: Thing) => (
        <PriceRow
            key={t.id}
            of={t}
            onEdit={() => setEditing(t.id)}
            onRetire={() => setRetiring(t)}
        />
    );
    const supplies = ITEMS.filter((t) => !isSold(t));

    return (
        <>
            <ItemGroup aria-label="Prices">
                {ITEMS.filter(isSold).map(row)}
            </ItemGroup>
            {supplies.length > 0 && (
                <section aria-labelledby="not-sold" className="mt-4">
                    <h2
                        id="not-sold"
                        className="text-2xl font-bold tracking-tight"
                    >
                        Not sold
                    </h2>
                    <p className="mb-2 text-sm text-muted-foreground">
                        Only for the shop. They have a stock and no price.
                    </p>
                    <ItemGroup aria-label="Not sold">
                        {supplies.map(row)}
                    </ItemGroup>
                </section>
            )}
            {editing && (
                <ItemForm
                    key={editing}
                    of={thing(editing)}
                    onOpen={setEditing}
                    onClose={() => setEditing(undefined)}
                />
            )}
            {retiring && (
                <Retire of={retiring} onClose={() => setRetiring(undefined)} />
            )}
        </>
    );
}

function PriceRow({
    of,
    onEdit,
    onRetire,
}: {
    of: Thing;
    onEdit: () => void;
    onRetire: () => void;
}) {
    const users = usersOf(of.id).length;
    const facts = isSold(of)
        ? [priceRange(of), WAYS[soldAs(of)] ?? KINDS[of.kind]].join(', ')
        : users
          ? `Used by ${users} ${users === 1 ? 'service' : 'services'}`
          : 'Nothing uses it yet';

    return (
        <Item
            role="listitem"
            size="sm"
            className="flex-nowrap items-start gap-3 px-0 py-2"
        >
            <ItemMedia className="translate-y-0!">
                <ThingPicture
                    of={of}
                    size={48}
                    className={of.retired ? 'opacity-40' : ''}
                />
            </ItemMedia>
            <ItemContent className="min-w-0 gap-0.5">
                <ItemTitle className="wrap-anywhere">
                    {of.name}
                    {of.retired && <Badge variant="secondary">Retired</Badge>}
                </ItemTitle>
                <ItemDescription className="line-clamp-none">
                    {facts}
                    {of.onHand !== undefined &&
                        `, ${units(of.onHand, of)} on hand`}
                </ItemDescription>
                {of.uses?.map((u) => (
                    <p key={u.id} className="text-sm wrap-anywhere">
                        <span className="text-muted-foreground">Uses </span>
                        {u.each
                            ? `${thing(u.id).name}: ${amountText(u)}`
                            : `${amountText(u)} ${thing(u.id).name}`}
                    </p>
                ))}
                {of.leftOut?.map((o) => (
                    <p
                        key={o.item + o.product}
                        className="text-sm wrap-anywhere"
                    >
                        <span className="text-muted-foreground">
                            Leaves out{' '}
                        </span>
                        {thing(o.product).name} of {thing(o.item).name}
                    </p>
                ))}
            </ItemContent>
            <ItemActions className="phone:hidden">
                <Button
                    type="button"
                    variant="outline"
                    aria-label={`Edit ${of.name}`}
                    onClick={onEdit}
                >
                    Edit
                </Button>
                <Button
                    type="button"
                    variant="outline"
                    aria-label={`Retire ${of.name}`}
                    onClick={onRetire}
                >
                    Retire
                </Button>
            </ItemActions>
            <ItemActions className="-mr-2.5 hidden phone:flex">
                <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                        <Button
                            variant="ghost"
                            size="icon"
                            aria-label={`Actions for ${of.name}`}
                        >
                            <EllipsisIcon />
                        </Button>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end" className="min-w-48">
                        <DropdownMenuItem
                            className="min-h-11 text-base"
                            onSelect={onEdit}
                        >
                            Edit
                        </DropdownMenuItem>
                        <DropdownMenuItem
                            className="min-h-11 text-base"
                            onSelect={onRetire}
                        >
                            Retire
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </ItemActions>
        </Item>
    );
}

/** As it is today, and for a product that is used it first names the services (AS1-6). */
function Retire({ of, onClose }: { of: Thing; onClose: () => void }) {
    const users = usersOf(of.id).map(({ item }) => item.name);

    return (
        <AlertDialog open onOpenChange={(open) => !open && onClose()}>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>Retire {of.name}?</AlertDialogTitle>
                    <AlertDialogDescription>
                        {users.length > 0 && (
                            <strong className="mb-2 block font-semibold text-warning">
                                {listed.format(users)}{' '}
                                {users.length === 1 ? 'uses' : 'use'} it.{' '}
                                {users.length === 1 ? 'It' : 'They'} will use it
                                no more.
                            </strong>
                        )}
                        {isSold(of)
                            ? 'The counter stops offering it. Past sales keep it, and you can put it back on the list later.'
                            : 'You can put it back on the list later.'}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <AlertDialogAction
                        variant="destructive"
                        onClick={() => {
                            usersOf(of.id).forEach(({ item }) =>
                                save(item.id, {
                                    uses: item.uses!.filter(
                                        (u) => u.id !== of.id,
                                    ),
                                }),
                            );
                            save(of.id, { retired: true });
                        }}
                    >
                        Retire
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
