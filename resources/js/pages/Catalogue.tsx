import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Empty from '@/components/Empty';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import ItemForm from '@/components/ItemForm';
import ItemRows from '@/components/ItemRows';
import ItemTable from '@/components/ItemTable';
import RetireItem from '@/components/RetireItem';
import type { RetireAnswers } from '@/components/RetireItem';
import SetupHeader from '@/components/SetupHeader';
import { Button } from '@/components/ui/button';
import { useWide } from '@/hooks/useWide';
import { counted } from '@/lib/labels';
import { catalogueItems as routes } from '@/lib/routes';
import { setupLayout } from '@/lib/setup';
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
    | { form: 'retire'; item: CatalogueItem };

/** What the counter sells and at what price (003 US2). A new price applies to new sales only. */
export default function Catalogue({
    items,
    kinds,
    pictures,
    suggested_colour,
}: {
    items: CatalogueItem[];
    kinds: ItemKind[];
    pictures: PictureChoices;
    suggested_colour: number;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    const wide = useWide();
    const [open, setOpen] = useState<Open | null>(null);
    const [busy, setBusy] = useState<string | null>(null);
    const [refused, setRefused] = useState<FormErrors>({});
    const add = () => setOpen({ form: 'add' });
    const close = () => setOpen(null);
    const retire = (item: CatalogueItem, answers: RetireAnswers) =>
        router.patch(
            routes.update.url(item.id),
            { active: '0' },
            { preserveScroll: true, ...answers },
        );
    const putBack = (item: CatalogueItem) =>
        router.patch(
            routes.update.url(item.id),
            { active: '1' },
            {
                preserveScroll: true,
                onStart: () => {
                    setBusy(item.id);
                    setRefused({});
                },
                onError: setRefused,
                onFinish: () => setBusy(null),
            },
        );
    const List = wide ? ItemTable : ItemRows;

    return (
        <>
            <SetupHeader
                page="items"
                shopId={shop.id}
                now={[counted(items.length, 'item'), `in ${shop.currency}`]}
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
                        items={items}
                        currency={shop.currency}
                        tz={shop.time_zone}
                        busy={busy}
                        onEdit={(item) => setOpen({ form: 'edit', item })}
                        onRetire={(item) => setOpen({ form: 'retire', item })}
                        onPutBack={putBack}
                    />
                </>
            )}
            {open?.form === 'retire' && (
                <RetireItem
                    name={open.item.name}
                    offeredBy={open.item.offered_by}
                    onRetire={(answers) => retire(open.item, answers)}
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
                    currency={shop.currency}
                    item={open.form === 'edit' ? open.item : undefined}
                    onClose={close}
                />
            )}
        </>
    );
}

Catalogue.layout = setupLayout('items');
