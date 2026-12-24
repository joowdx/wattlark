import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import ConfirmButton from '@/components/ConfirmButton';
import DataTable from '@/components/DataTable';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Mosaic from '@/components/Mosaic';
import Named from '@/components/Named';
import PageHeader from '@/components/PageHeader';
import Picture from '@/components/Picture';
import SetupTabs from '@/components/SetupTabs';
import { DayTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ITEM_KINDS } from '@/lib/labels';
import { PANEL } from '@/lib/look';
import { catalogueItems as routes } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { CatalogueItem, ItemKind, SharedProps } from '@/types';

/** What the counter sells and at what price (003 US2). A new price applies to new sales only. */
export default function Catalogue({
    items,
    kinds,
}: {
    items: CatalogueItem[];
    kinds: ItemKind[];
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    const [adding, setAdding] = useState(items.length === 0);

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
            {adding ? (
                <AddItem
                    shopId={shop.id}
                    kinds={kinds}
                    onDone={() => setAdding(false)}
                    onCancel={
                        items.length > 0 ? () => setAdding(false) : undefined
                    }
                />
            ) : (
                <Button className="self-start" onClick={() => setAdding(true)}>
                    Add item
                </Button>
            )}
            {items.length > 0 && (
                <ItemTable items={items} tz={shop.time_zone} />
            )}
        </>
    );
}

Catalogue.layout = { title: 'Price list', section: 'setup', tint: '#4B2A86' };

/** The last cell holds a row's buttons and the form Edit opens, so on a phone it is as wide as the card. */
function ItemTable({ items, tz }: { items: CatalogueItem[]; tz: string }) {
    return (
        <div className="phone:[&_td:last-child]:col-span-2 [&_tr:has(form)>td]:align-top">
            <DataTable
                label="Price list"
                rows={items}
                rowKey={(item) => item.id}
                rowProps={(item) => ({ id: `item-${item.id}` })}
                columns={[
                    {
                        key: 'item',
                        label: 'Item',
                        cell: (item) => <ItemName item={item} />,
                    },
                    {
                        key: 'kind',
                        label: 'Kind',
                        cell: (item) => ITEM_KINDS[item.kind],
                    },
                    {
                        key: 'price',
                        label: 'Price',
                        align: 'end',
                        cell: (item) => (
                            <>
                                {item.price.text}
                                <span className="block text-sm text-muted-foreground">
                                    {item.unit && `per ${item.unit}, `}since{' '}
                                    <DayTime ms={item.price_from_ms} tz={tz} />
                                </span>
                            </>
                        ),
                    },
                    {
                        key: 'actions',
                        label: '',
                        cell: (item) => <ItemActions item={item} />,
                    },
                ]}
            />
        </div>
    );
}

function ItemName({ item }: { item: CatalogueItem }) {
    return (
        <Named
            picture={
                <Picture
                    kind={item.kind}
                    colour={item.colour}
                    dimmed={!item.active}
                    size={42}
                />
            }
            notes={item.on_hand !== null && `${item.on_hand} on hand`}
        >
            <span className="flex flex-wrap items-center gap-x-2 gap-y-1 wrap-anywhere">
                {item.name}
                {!item.active && <Badge variant="secondary">Retired</Badge>}
                {item.low && <span className="text-sm text-warning">Low</span>}
            </span>
        </Named>
    );
}

function AddItem({
    shopId,
    kinds,
    onDone,
    onCancel,
}: {
    shopId: string;
    kinds: ItemKind[];
    onDone: () => void;
    onCancel?: () => void;
}) {
    const [kind, setKind] = useState<ItemKind>(kinds[0]);

    return (
        <Form
            {...routes.store.form(shopId)}
            onSuccess={onDone}
            disableWhileProcessing
            className={cn(
                PANEL,
                'grid grid-cols-1 gap-5 min-[821px]:grid-cols-2',
            )}
        >
            {({ processing, errors }) => (
                <>
                    <FormError errors={errors} className="col-span-full" />
                    <Field
                        id="item-name"
                        name="name"
                        label="Name"
                        hint="As the counter shows it, like Wash or Detergent."
                        autoComplete="off"
                        error={errors.name}
                    />
                    <Field id="item-kind" label="Sold for" error={errors.kind}>
                        <Choice
                            id="item-kind"
                            name="kind"
                            value={kind}
                            onValueChange={(k) => setKind(k as ItemKind)}
                            aria-invalid={errors.kind ? true : undefined}
                            options={kinds.map((k) => ({
                                value: k,
                                label: ITEM_KINDS[k],
                            }))}
                        />
                    </Field>
                    <PriceField id="item-price" error={errors.price} />
                    {kind === 'product' && (
                        <>
                            <Field
                                id="item-unit"
                                name="unit"
                                label="Sold by the"
                                hint="What one unit is, like sachet or bottle."
                                autoComplete="off"
                                error={errors.unit}
                            />
                            <Field
                                id="item-opening"
                                name="opening"
                                label="Units on the shelf now"
                                inputMode="numeric"
                                autoComplete="off"
                                defaultValue="0"
                                error={errors.opening}
                            />
                            <LowStockField
                                id="item-low"
                                error={errors.low_stock}
                            />
                        </>
                    )}
                    <div className="col-span-full flex flex-wrap gap-3">
                        <Button
                            type="submit"
                            disabled={processing}
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Adding…' : 'Add the item'}
                        </Button>
                        {onCancel && (
                            <Button
                                type="button"
                                variant="outline"
                                onClick={onCancel}
                            >
                                Cancel
                            </Button>
                        )}
                    </div>
                </>
            )}
        </Form>
    );
}

function PriceField({
    id,
    error,
    defaultValue,
}: {
    id: string;
    error?: string;
    defaultValue?: string;
}) {
    return (
        <Field
            id={id}
            name="price"
            label="Price"
            hint="Like 60 or 12.50."
            inputMode="decimal"
            autoComplete="off"
            defaultValue={defaultValue}
            error={error}
        />
    );
}

function LowStockField({
    id,
    error,
    defaultValue,
}: {
    id: string;
    error?: string;
    defaultValue?: number | null;
}) {
    return (
        <Field
            id={id}
            name="low_stock"
            label="Low at"
            hint="Marked low at this many units or fewer. Leave empty for no warning."
            inputMode="numeric"
            autoComplete="off"
            defaultValue={defaultValue?.toString() ?? ''}
            error={error}
        />
    );
}

function ItemActions({ item }: { item: CatalogueItem }) {
    const [open, setOpen] = useState(false);
    const [busy, setBusy] = useState(false);
    const id = `item-${item.id}`;
    const setActive = (active: boolean) =>
        router.patch(
            routes.update.url(item.id),
            { active: active ? '1' : '0' },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
            },
        );

    return (
        <div className="flex flex-col items-end gap-4 phone:items-stretch wide:w-80">
            <div className="flex gap-2">
                <Button
                    variant="outline"
                    aria-expanded={open}
                    aria-controls={`${id}-form`}
                    onClick={() => setOpen(!open)}
                >
                    {open ? 'Close' : 'Edit'}
                </Button>
                {item.active ? (
                    <ConfirmButton
                        title={`Retire ${item.name}?`}
                        description="The counter stops offering it. Past sales keep it, and you can put it back on the list later."
                        confirmLabel="Retire"
                        busyLabel="Retiring…"
                        processing={busy}
                        variant="outline"
                        onConfirm={() => setActive(false)}
                    >
                        Retire
                    </ConfirmButton>
                ) : (
                    <Button
                        disabled={busy}
                        aria-busy={busy || undefined}
                        onClick={() => setActive(true)}
                    >
                        {busy ? 'Restoring…' : 'Put back'}
                    </Button>
                )}
            </div>
            {open && (
                <Form
                    id={`${id}-form`}
                    {...routes.update.form(item.id)}
                    options={{ preserveScroll: true }}
                    onSuccess={() => setOpen(false)}
                    disableWhileProcessing
                    className={cn(
                        PANEL,
                        'flex w-72 flex-col gap-5 phone:w-full phone:p-0 wide:w-full',
                    )}
                >
                    {({ errors, processing }) => (
                        <>
                            <FormError errors={errors} />
                            <Field
                                id={`${id}-name`}
                                name="name"
                                label="Name"
                                defaultValue={item.name}
                                autoComplete="off"
                                error={errors.name}
                            />
                            <PriceField
                                id={`${id}-price`}
                                defaultValue={(item.price.minor / 100).toFixed(
                                    2,
                                )}
                                error={errors.price}
                            />
                            {item.kind === 'product' && (
                                <>
                                    <Field
                                        id={`${id}-unit`}
                                        name="unit"
                                        label="Sold by the"
                                        defaultValue={item.unit ?? ''}
                                        autoComplete="off"
                                        error={errors.unit}
                                    />
                                    <LowStockField
                                        id={`${id}-low`}
                                        defaultValue={item.low_stock}
                                        error={errors.low_stock}
                                    />
                                </>
                            )}
                            <p className="text-sm text-muted-foreground">
                                {ITEM_KINDS[item.kind]} stays as it is. To sell
                                it as another kind, retire it and add a new
                                item.
                            </p>
                            <Button
                                type="submit"
                                className="self-start"
                                disabled={processing}
                                aria-busy={processing || undefined}
                            >
                                {processing ? 'Saving…' : 'Save'}
                            </Button>
                        </>
                    )}
                </Form>
            )}
        </div>
    );
}
