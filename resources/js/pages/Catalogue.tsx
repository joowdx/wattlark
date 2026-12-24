import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Empty from '@/components/Empty';
import ItemForm from '@/components/ItemForm';
import ItemRows from '@/components/ItemRows';
import ItemTable from '@/components/ItemTable';
import Mosaic from '@/components/Mosaic';
import PageHeader from '@/components/PageHeader';
import RetireItem from '@/components/RetireItem';
import SetupTabs from '@/components/SetupTabs';
import { Button } from '@/components/ui/button';
import { useWide } from '@/hooks/useWide';
import { catalogueItems as routes } from '@/lib/routes';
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
    const add = () => setOpen({ form: 'add' });
    const close = () => setOpen(null);
    const setActive = (
        item: CatalogueItem,
        active: boolean,
        settled: () => void,
    ) =>
        router.patch(
            routes.update.url(item.id),
            { active: active ? '1' : '0' },
            { preserveScroll: true, onFinish: settled },
        );
    const List = wide ? ItemTable : ItemRows;

    return (
        <>
            <PageHeader
                label="Setup"
                title="Price list"
                picture={items.length > 0 && <Mosaic of={items} />}
            >
                {items.length === 1 ? '1 item' : `${items.length} items`} · What
                the counter sells, in {shop.currency}. A new price applies to
                sales from then on; past sales keep theirs.
            </PageHeader>
            <SetupTabs shopId={shop.id} current="items" />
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
                    <List
                        items={items}
                        tz={shop.time_zone}
                        busy={busy}
                        onEdit={(item) => setOpen({ form: 'edit', item })}
                        onRetire={(item) => setOpen({ form: 'retire', item })}
                        onPutBack={(item) => {
                            setBusy(item.id);
                            setActive(item, true, () => setBusy(null));
                        }}
                    />
                </>
            )}
            {open?.form === 'retire' && (
                <RetireItem
                    name={open.item.name}
                    onRetire={(settled) => setActive(open.item, false, settled)}
                    onClose={close}
                />
            )}
            {(open?.form === 'add' || open?.form === 'edit') && (
                <ItemForm
                    shopId={shop.id}
                    kinds={kinds}
                    pictures={pictures}
                    suggestedColour={suggested_colour}
                    item={open.form === 'edit' ? open.item : undefined}
                    onClose={close}
                />
            )}
        </>
    );
}

Catalogue.layout = { title: 'Price list', section: 'setup', tint: '#4B2A86' };
