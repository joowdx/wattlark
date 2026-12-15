import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import SetupNav from '@/components/SetupNav';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout';
import { ITEM_KINDS } from '@/lib/labels';
import { catalogueItems as routes } from '@/lib/routes';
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
        <AppLayout title="Price list" section="setup">
            <SetupNav shopId={shop.id} current="items" />

            <div className="max-w-2xl space-y-4">
                <Heading
                    title="Price list"
                    description={`What the counter sells, in ${shop.currency}. A new price applies to sales from then on; past sales keep theirs.`}
                />
                {adding ? (
                    <AddItem
                        shopId={shop.id}
                        kinds={kinds}
                        onDone={() => setAdding(false)}
                        onCancel={
                            items.length > 0
                                ? () => setAdding(false)
                                : undefined
                        }
                    />
                ) : (
                    <Button onClick={() => setAdding(true)}>Add item</Button>
                )}
            </div>

            <ul className="max-w-2xl divide-y overflow-hidden rounded-xl border bg-card shadow-xs empty:hidden">
                {items.map((item) => (
                    <ItemRow key={item.id} item={item} />
                ))}
            </ul>
        </AppLayout>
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
            className="flex max-w-md flex-col gap-6 rounded-xl border p-4"
        >
            {({ processing, errors }) => (
                <>
                    <FormError errors={errors} />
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
                    <div className="flex gap-3">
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

function ItemRow({ item }: { item: CatalogueItem }) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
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
        <li id={id} className="px-4 py-3">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="min-w-0 space-y-1">
                    <div className="flex items-center gap-2">
                        <h2 className="truncate text-sm font-medium">
                            {item.name}
                        </h2>
                        {!item.active && (
                            <Badge variant="secondary">Retired</Badge>
                        )}
                        {item.low && <Badge variant="destructive">Low</Badge>}
                    </div>
                    <div className="text-sm text-muted-foreground">
                        {item.price.text}
                        {item.unit && ` per ${item.unit}`} ·{' '}
                        {ITEM_KINDS[item.kind]}
                        {item.on_hand !== null &&
                            ` · ${item.on_hand} on hand`}{' '}
                        · since{' '}
                        <ShopTime
                            ms={item.price_from_ms}
                            tz={tz}
                            seconds={false}
                        />
                    </div>
                </div>
                <div className="flex flex-none gap-2">
                    <Button
                        variant="outline"
                        size="sm"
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
                            size="sm"
                            disabled={busy}
                            aria-busy={busy || undefined}
                            onClick={() => setActive(true)}
                        >
                            {busy ? 'Restoring…' : 'Put back'}
                        </Button>
                    )}
                </div>
            </div>
            {open && (
                <Form
                    id={`${id}-form`}
                    {...routes.update.form(item.id)}
                    options={{ preserveScroll: true }}
                    onSuccess={() => setOpen(false)}
                    disableWhileProcessing
                    className="mt-4 flex max-w-md flex-col gap-6 pb-2"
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
        </li>
    );
}
