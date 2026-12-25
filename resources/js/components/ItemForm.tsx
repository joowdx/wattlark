import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OverlayForm } from '@/components/OverlayForm';
import { PLAIN } from '@/components/ItemPicture';
import type { ItemPictureKind } from '@/components/ItemPicture';
import Picture from '@/components/Picture';
import PicturePicker from '@/components/PicturePicker';
import type { Chosen } from '@/components/PicturePicker';
import { FieldDescription } from '@/components/ui/field';
import { ITEM_KINDS } from '@/lib/labels';
import { catalogueItems as routes } from '@/lib/routes';
import type { CatalogueItem, ItemKind, PictureChoices } from '@/types';

/** Adds an item to the price list, or changes `item`, over the page. */
export default function ItemForm({
    shopId,
    kinds,
    pictures,
    suggestedColour,
    item,
    onClose,
}: {
    shopId: string;
    kinds: ItemKind[];
    pictures: PictureChoices;
    suggestedColour: number;
    item?: CatalogueItem;
    onClose: () => void;
}) {
    // The page behind may bring the item again while the form is open: the form keeps its own.
    const [start] = useState(item);
    const [kind, setKind] = useState<ItemKind>(start?.kind ?? kinds[0]);
    const starting = (of: ItemKind): Chosen => {
        if (start?.icon && start.colour !== null) {
            return { icon: start.icon, colour: start.colour };
        }

        return of === 'product'
            ? { icon: PLAIN.product.icon, colour: suggestedColour }
            : PLAIN.service;
    };
    const [chosen, setChosen] = useState(() => starting(kind));
    const id = start ? `item-${start.id}` : 'item';

    return (
        <FormOverlay
            title={start ? `Edit ${start.name}` : 'Add item'}
            onClose={onClose}
        >
            <OverlayForm
                form={
                    start
                        ? routes.update.form(start.id)
                        : routes.store.form(shopId)
                }
                save={start ? 'Save' : 'Add the item'}
                saving={start ? 'Saving…' : 'Adding…'}
            >
                {({ errors }) => (
                    <>
                        {!start && (
                            <Field
                                id={`${id}-kind`}
                                label="Sold for"
                                error={errors.kind}
                            >
                                <Choice
                                    id={`${id}-kind`}
                                    name="kind"
                                    value={kind}
                                    onValueChange={(k) => {
                                        setKind(k as ItemKind);
                                        setChosen(starting(k as ItemKind));
                                    }}
                                    aria-invalid={
                                        errors.kind ? true : undefined
                                    }
                                    options={kinds.map((k) => ({
                                        value: k,
                                        label: ITEM_KINDS[k],
                                    }))}
                                />
                            </Field>
                        )}
                        <div className="flex items-start gap-5 phone:gap-3">
                            {/* As tall as Name and Price beside it (FR-006). */}
                            <div
                                data-part="picture"
                                className="w-[10.65rem] shrink-0"
                            >
                                <Picture kind={kind} {...chosen} />
                            </div>
                            <div className="flex min-w-0 flex-1 flex-col gap-5">
                                <Field
                                    id={`${id}-name`}
                                    name="name"
                                    label="Name"
                                    placeholder="Like Wash"
                                    autoComplete="off"
                                    defaultValue={start?.name}
                                    error={errors.name}
                                />
                                <Field
                                    id={`${id}-price`}
                                    name="price"
                                    label="Price"
                                    placeholder="Like 12.50"
                                    inputMode="decimal"
                                    autoComplete="off"
                                    defaultValue={
                                        start &&
                                        (start.price.minor / 100).toFixed(2)
                                    }
                                    error={errors.price}
                                />
                            </div>
                        </div>
                        {kind === 'product' && (
                            <Stock id={id} item={start} errors={errors} />
                        )}
                        {isPictured(kind) && (
                            <PicturePicker
                                id={id}
                                kind={kind}
                                choices={pictures}
                                chosen={chosen}
                                onChoose={setChosen}
                                errors={errors}
                            />
                        )}
                        {start && (
                            <FieldDescription>
                                A new price applies to sales from then on; past
                                sales keep theirs. {ITEM_KINDS[start.kind]}{' '}
                                stays as it is. To sell it as another kind,
                                retire it and add a new item.
                            </FieldDescription>
                        )}
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}

/** Whether the owner chooses the picture; a washer or dryer item has the machine's. */
function isPictured(kind: ItemKind): kind is ItemPictureKind {
    return kind === 'service' || kind === 'product';
}

/** What only a product has: its unit, what is on the shelf when it is added, and when it is low. */
function Stock({
    id,
    item,
    errors,
}: {
    id: string;
    item?: CatalogueItem;
    errors: Partial<Record<string, string>>;
}) {
    return (
        <div className="grid grid-cols-2 items-start gap-5 phone:gap-3.5">
            <Field
                id={`${id}-unit`}
                name="unit"
                label="Sold by the"
                hint="Like sachet or bottle."
                autoComplete="off"
                defaultValue={item?.unit ?? ''}
                error={errors.unit}
            />
            {!item && (
                <Field
                    id={`${id}-opening`}
                    name="opening"
                    label="Units on the shelf now"
                    inputMode="numeric"
                    autoComplete="off"
                    defaultValue="0"
                    error={errors.opening}
                />
            )}
            <Field
                id={`${id}-low`}
                name="low_stock"
                label="Low at"
                hint="Marked low at this many or fewer. Empty for no warning."
                inputMode="numeric"
                autoComplete="off"
                defaultValue={item?.low_stock?.toString() ?? ''}
                error={errors.low_stock}
                className={item ? undefined : 'col-span-full'}
            />
        </div>
    );
}
