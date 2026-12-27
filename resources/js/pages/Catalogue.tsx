import type { VisitOptions } from '@inertiajs/core';
import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Empty from '@/components/Empty';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import ItemForm from '@/components/ItemForm';
import ItemRows from '@/components/ItemRows';
import ItemTable from '@/components/ItemTable';
import RetireItem from '@/components/RetireItem';
import SetupHeader from '@/components/SetupHeader';
import { Button } from '@/components/ui/button';
import { useWide } from '@/hooks/useWide';
import { counted } from '@/lib/labels';
import { priceRows } from '@/lib/priceList';
import type { Priced } from '@/lib/priceList';
import { catalogueItems, itemVariants } from '@/lib/routes';
import { setupLayout } from '@/lib/setup';
import type { Family } from '@/lib/variants';
import type {
    CatalogueItem,
    ItemKind,
    PictureChoices,
    SharedProps,
} from '@/types';

/** What is open over the list: the form for a new item or for one of them, or a question. */
type Open =
    | { form: 'add' }
    | { form: 'edit'; item: CatalogueItem }
    | { form: 'retire'; which: Priced };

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

/** What the counter sells and at what price (003 US2). A new price applies to new sales only. */
export default function Catalogue({
    items,
    families,
    kinds,
    pictures,
    suggested_colour,
}: {
    items: CatalogueItem[];
    families: Family[];
    kinds: ItemKind[];
    pictures: PictureChoices;
    suggested_colour: number;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    const wide = useWide();
    const [open, setOpen] = useState<Open | null>(null);
    const [shown, setShown] = useState<string[]>([]);
    const [busy, setBusy] = useState<string | null>(null);
    const [refused, setRefused] = useState<FormErrors>({});
    const add = () => setOpen({ form: 'add' });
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
    const List = wide ? ItemTable : ItemRows;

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
                    <Button data-add className="self-start" onClick={add}>
                        Add item
                    </Button>
                    <FormError errors={{ _form: refused.active, ...refused }} />
                    <List
                        rows={rows}
                        items={items}
                        currency={shop.currency}
                        tz={shop.time_zone}
                        busy={busy}
                        open={shown}
                        onOpen={(id) =>
                            setShown((now) =>
                                now.includes(id)
                                    ? now.filter((o) => o !== id)
                                    : [...now, id],
                            )
                        }
                        onEdit={(item) => setOpen({ form: 'edit', item })}
                        onRetire={(which) => setOpen({ form: 'retire', which })}
                        onPutBack={putBack}
                    />
                </>
            )}
            {open?.form === 'retire' && (
                <RetireItem
                    name={open.which.name}
                    offeredBy={open.which.item?.offered_by}
                    onRetire={(answers) => turn(open.which, false, answers)}
                    onClose={close}
                />
            )}
            {(open?.form === 'add' || open?.form === 'edit') && (
                <ItemForm
                    shopId={shop.id}
                    kinds={kinds}
                    pictures={pictures}
                    suggestedColour={suggested_colour}
                    items={items}
                    families={families}
                    currency={shop.currency}
                    item={open.form === 'edit' ? open.item : undefined}
                    onClose={close}
                />
            )}
        </>
    );
}

Catalogue.layout = setupLayout('items');
