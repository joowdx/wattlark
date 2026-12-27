import type { VisitOptions } from '@inertiajs/core';
import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import DeleteItem from '@/components/DeleteItem';
import Empty from '@/components/Empty';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import ItemForm from '@/components/ItemForm';
import ItemRows from '@/components/ItemRows';
import ItemTable from '@/components/ItemTable';
import KindOrder from '@/components/queues/KindOrder';
import RetireItem from '@/components/RetireItem';
import SectionHeading from '@/components/SectionHeading';
import SetupHeader from '@/components/SetupHeader';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { useWide } from '@/hooks/useWide';
import { counted } from '@/lib/labels';
import { priceRows } from '@/lib/priceList';
import type { Priced, PriceRow } from '@/lib/priceList';
import { catalogueItems, itemVariants } from '@/lib/routes';
import { setupLayout } from '@/lib/setup';
import type { Family } from '@/lib/variants';
import type {
    CatalogueItem,
    ItemKind,
    PictureChoices,
    QueueName,
    SharedProps,
} from '@/types';

/** What is open over the list: a form for an item or for the order, or a question. */
type Open =
    | { form: 'add' | 'order' }
    | { form: 'edit'; item: CatalogueItem }
    | { form: 'retire'; which: Priced }
    | { form: 'delete'; row: PriceRow };

type View = 'active' | 'retired';

/** Retires an item or one of its variants, or puts it back. */
function turn({ item, family }: Priced, on: boolean, visit: VisitOptions) {
    const data = { active: on ? '1' : '0' };
    const options = { preserveScroll: true, ...visit };

    if (family) {
        router.put(itemVariants.update.url(item!.id), data, options);
    } else {
        router.patch(catalogueItems.update.url(item!.id), data, options);
    }
}

/** Deletes an item, with all its variants (030). */
const remove = ({ item }: PriceRow, visit: VisitOptions) =>
    router.delete(catalogueItems.destroy.url(item.id), {
        preserveScroll: true,
        ...visit,
    });

/** What the counter sells and at what price (003 US2). A new price applies to new sales only. */
export default function Catalogue({
    items,
    families,
    kinds,
    queues,
    pictures,
    suggested_colour,
}: {
    items: CatalogueItem[];
    families: Family[];
    /** All five, in the order of Sale. */
    kinds: ItemKind[];
    queues: QueueName[];
    pictures: PictureChoices;
    suggested_colour: number;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    const wide = useWide();
    const [open, setOpen] = useState<Open | null>(null);
    const [view, setView] = useState<View>('active');
    const [shown, setShown] = useState<string[]>([]);
    const [busy, setBusy] = useState<string | null>(null);
    const [refused, setRefused] = useState<FormErrors>({});
    const add = () => setOpen({ form: 'add' });
    const edit = (item: CatalogueItem) => setOpen({ form: 'edit', item });
    const close = () => setOpen(null);
    const putBack = (which: Priced) =>
        turn(which, true, {
            onStart: () => {
                setBusy(which.id);
                setRefused({});
            },
            onError: setRefused,
            onFinish: () => setBusy(null),
        });
    const rows = priceRows(items, families);
    const active = rows.filter(({ item }) => item.active);
    const retired = rows.filter(({ item }) => !item.active);
    const viewed = view === 'active' ? active : retired;
    const [sold, notSold] = [true, false].map((isSold) =>
        viewed.filter(({ item }) => (item.sold !== 'not_sold') === isSold),
    );
    const List = wide ? ItemTable : ItemRows;
    const list = {
        items,
        queues,
        currency: shop.currency,
        tz: shop.time_zone,
        busy,
        open: shown,
        onOpen: (id: string) =>
            setShown((now) =>
                now.includes(id) ? now.filter((o) => o !== id) : [...now, id],
            ),
        onEdit: edit,
        onRetire: (which: Priced) => setOpen({ form: 'retire', which }),
        onPutBack: putBack,
        onDelete: (row: PriceRow) => setOpen({ form: 'delete', row }),
    };

    return (
        <>
            <SetupHeader
                page="items"
                shopId={shop.id}
                now={[counted(rows.length, 'item'), `in ${shop.currency}`]}
            />
            {items.length === 0 ? (
                <Empty action={{ label: 'Add item', onClick: add }}>
                    There are no items yet. The counter sells what is on this
                    list.
                </Empty>
            ) : (
                <>
                    <div className="flex flex-wrap items-center gap-3">
                        <Button data-add onClick={add}>
                            Add item
                        </Button>
                        <Button
                            variant="outline"
                            onClick={() => setOpen({ form: 'order' })}
                        >
                            Order
                        </Button>
                        <ToggleGroup
                            type="single"
                            variant="outline"
                            aria-label="Show"
                            value={view}
                            onValueChange={(v) => v && setView(v as View)}
                        >
                            <ToggleGroupItem
                                value="active"
                                className="h-11 px-4"
                            >
                                Active ({active.length})
                            </ToggleGroupItem>
                            <ToggleGroupItem
                                value="retired"
                                className="h-11 px-4"
                            >
                                Retired ({retired.length})
                            </ToggleGroupItem>
                        </ToggleGroup>
                    </div>
                    <FormError errors={{ _form: refused.active, ...refused }} />
                    {viewed.length === 0 && (
                        <p className="text-muted-foreground">
                            No {view} items.
                        </p>
                    )}
                    {sold.length > 0 && (
                        <List {...list} label="Prices" rows={sold} />
                    )}
                    {notSold.length > 0 && (
                        <section
                            aria-labelledby="not-sold"
                            className="flex flex-col gap-3"
                        >
                            <SectionHeading
                                id="not-sold"
                                note="Only for the shop. They have a stock and no price."
                            >
                                Not sold
                            </SectionHeading>
                            <List {...list} label="Not sold" rows={notSold} />
                        </section>
                    )}
                </>
            )}
            {open?.form === 'order' && (
                <KindOrder shopId={shop.id} kinds={kinds} onClose={close} />
            )}
            {open?.form === 'retire' && (
                <RetireItem
                    name={open.which.name}
                    item={open.which.item}
                    onRetire={(answers) => turn(open.which, false, answers)}
                    onClose={close}
                />
            )}
            {open?.form === 'delete' && (
                <DeleteItem
                    of={open.row}
                    onDelete={(answers) => remove(open.row, answers)}
                    onClose={close}
                />
            )}
            {(open?.form === 'add' || open?.form === 'edit') && (
                <ItemForm
                    key={open.form === 'edit' ? open.item.id : 'add'}
                    shopId={shop.id}
                    kinds={kinds}
                    queues={queues}
                    pictures={pictures}
                    suggestedColour={suggested_colour}
                    items={items}
                    families={families}
                    currency={shop.currency}
                    item={open.form === 'edit' ? open.item : undefined}
                    onOpen={edit}
                    onAdded={() => setView('active')}
                    onClose={close}
                />
            )}
        </>
    );
}

Catalogue.layout = setupLayout('items');
