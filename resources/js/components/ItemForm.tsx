import { useState } from 'react';
import AddOnsField from '@/components/AddOnsField';
import AsksFields from '@/components/AsksFields';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import PackageFields, { PriceDifference } from '@/components/PackageFields';
import { OverlayForm } from '@/components/OverlayForm';
import { PLAIN } from '@/components/ItemPicture';
import type { ItemPictureKind } from '@/components/ItemPicture';
import Picture from '@/components/Picture';
import PicturePicker from '@/components/PicturePicker';
import type { Chosen } from '@/components/PicturePicker';
import SoldField from '@/components/SoldField';
import { FieldDescription } from '@/components/ui/field';
import VariantFields from '@/components/variants/VariantFields';
import { useVariantDraft } from '@/hooks/useVariantDraft';
import { startingAsks } from '@/lib/asks';
import { ITEM_KINDS } from '@/lib/labels';
import { draft, sentParts, separately, typedMinor } from '@/lib/packages';
import type { DraftPart } from '@/lib/packages';
import { catalogueItems as routes, itemVariants } from '@/lib/routes';
import { canBeAddOn, hasWay, startingWay, wayOf } from '@/lib/soldAs';
import { cn } from '@/lib/utils';
import type { Family } from '@/lib/variants';
import type { Asked, CatalogueItem, ItemKind, PictureChoices } from '@/types';

/** Adds an item to the price list, or changes `item`, over the page. */
export default function ItemForm({
    shopId,
    kinds,
    pictures,
    suggestedColour,
    items,
    families,
    currency,
    item,
    onClose,
}: {
    shopId: string;
    kinds: ItemKind[];
    pictures: PictureChoices;
    suggestedColour: number;
    /** The whole price list, for what a package can have in it. */
    items: CatalogueItem[];
    families: Family[];
    currency: string;
    /** One of its variants when it has them: the form is for all of them. */
    item?: CatalogueItem;
    onClose: () => void;
}) {
    // The page behind may bring the item again while the form is open: the form keeps its own.
    const [start] = useState(item);
    const [family] = useState(() =>
        families.find(({ id }) => id === item?.family),
    );
    const [kind, setKind] = useState<ItemKind>(start?.kind ?? kinds[0]);
    const starting = (of: ItemKind): Chosen => {
        if (start?.icon && start.colour !== null) {
            return { icon: start.icon, colour: start.colour };
        }

        return of === 'product' || of === 'package'
            ? { icon: PLAIN[of].icon, colour: suggestedColour }
            : PLAIN.service;
    };
    const [chosen, setChosen] = useState(() => starting(kind));
    const [asked, setAsked] = useState<Asked>(
        () => start ?? startingAsks(kind),
    );
    const id = start ? `item-${start.id}` : 'item';
    const isPackage = kind === 'package';
    const [parts, setParts] = useState(() => (start?.parts ?? []).map(draft));
    const [way, setWay] = useState(() =>
        start ? wayOf(start) : startingWay(kind),
    );
    const [addOns, setAddOns] = useState(start?.add_ons ?? []);
    const [refused, setRefused] = useState<{
        parts: DraftPart[];
        addOns: string[];
    }>({ parts: [], addOns: [] });
    const variants = useVariantDraft(
        family
            ? items.filter((i) => i.family === family.id)
            : start
              ? [start]
              : [],
        family,
        { can: hasWay(kind), isProduct: kind === 'product' },
    );
    const name = family?.name ?? start?.name;
    // An item that has variants, or gets them, is saved with all of them.
    const update = family || variants.on ? itemVariants.update : routes.update;
    const sum = isPackage ? separately(parts, items) : 0;
    // Null while the price of a package follows the sum of its parts.
    const [typed, setTyped] = useState(() =>
        start && start.price.minor !== sum
            ? priceText(start.price.minor)
            : null,
    );
    const price = typed ?? (sum > 0 ? priceText(sum) : '');
    const differs = sum > 0 && typedMinor(price) !== sum;
    const useSum = () => {
        setTyped(null);
        document.getElementById(`${id}-price`)?.focus();
    };

    return (
        <FormOverlay
            title={start ? `Edit ${name}` : 'Add item'}
            onClose={onClose}
        >
            <OverlayForm
                form={{
                    ...(start
                        ? update.form(start.id)
                        : routes.store.form(shopId)),
                    transform: (data) => ({
                        ...data,
                        ...(isPackage && { parts: sentParts(parts) }),
                        ...(kind !== 'product' && { add_ons: addOns }),
                        ...variants.body(kind === 'product' ? [] : addOns),
                    }),
                }}
                onRefused={() => {
                    setRefused({ parts, addOns });
                    variants.onRefused();
                }}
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
                                        setAsked(startingAsks(k as ItemKind));
                                        setWay(startingWay(k as ItemKind));
                                        setAddOns([]);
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
                        <div className="flex flex-wrap items-start gap-5 phone:gap-3">
                            {/* As tall as Name and Price beside it (FR-006). */}
                            <div
                                data-part="picture"
                                className={cn(
                                    'shrink-0',
                                    variants.on ? 'w-19' : 'w-[10.65rem]',
                                    isPackage && 'phone:w-28',
                                )}
                            >
                                <Picture kind={kind} {...chosen} />
                            </div>
                            <div className="flex min-w-32 flex-1 flex-col gap-5">
                                <Field
                                    id={`${id}-name`}
                                    name="name"
                                    label="Name"
                                    placeholder={
                                        isPackage
                                            ? 'Like Standard'
                                            : 'Like Wash'
                                    }
                                    autoComplete="off"
                                    defaultValue={name}
                                    error={errors.name}
                                />
                                {!variants.on && (
                                    <Field
                                        id={`${id}-price`}
                                        name="price"
                                        label="Price"
                                        placeholder={
                                            isPackage
                                                ? 'Like 130'
                                                : 'Like 12.50'
                                        }
                                        inputMode="decimal"
                                        autoComplete="off"
                                        value={price}
                                        onChange={(e) =>
                                            setTyped(e.target.value)
                                        }
                                        hint={
                                            sum > 0 &&
                                            !differs &&
                                            'The items cost this separately.'
                                        }
                                        error={errors.price}
                                        {...(differs && {
                                            'aria-describedby': errors.price
                                                ? `${id}-price-error ${id}-difference`
                                                : `${id}-difference`,
                                        })}
                                    />
                                )}
                            </div>
                        </div>
                        {differs && (
                            <PriceDifference
                                id={`${id}-difference`}
                                sum={sum}
                                price={typedMinor(price)}
                                currency={currency}
                                onUseSum={useSum}
                            />
                        )}
                        {isPackage && (
                            <PackageFields
                                id={id}
                                items={items}
                                parts={parts}
                                onChange={setParts}
                                sent={refused.parts}
                                errors={errors}
                            />
                        )}
                        {variants.can && (
                            <VariantFields
                                id={id}
                                draft={variants}
                                errors={errors}
                            />
                        )}
                        {kind === 'product' && (
                            <Stock
                                id={id}
                                item={start}
                                hasVariants={variants.on}
                                errors={errors}
                            />
                        )}
                        {hasWay(kind) && (
                            <SoldField
                                id={id}
                                way={way}
                                onChange={setWay}
                                errors={errors}
                            />
                        )}
                        {kind !== 'product' && (
                            <AddOnsField
                                id={id}
                                items={items}
                                pickable={items.filter((i) =>
                                    canBeAddOn(i, start),
                                )}
                                offered={addOns}
                                onChange={setAddOns}
                                sent={refused.addOns}
                                errors={errors}
                                variants={
                                    variants.on
                                        ? {
                                              options: variants.options,
                                              notFor: variants.notFor,
                                              onNotFor: variants.setNotFor,
                                          }
                                        : undefined
                                }
                            />
                        )}
                        <AsksFields
                            id={id}
                            kind={kind}
                            asked={asked}
                            wasTracked={start?.tracked ?? false}
                            onChange={setAsked}
                            errors={errors}
                        />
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

const priceText = (minor: number) => (minor / 100).toFixed(2);

/** Whether the owner chooses the picture; a washer or dryer item has the machine's. */
function isPictured(kind: ItemKind): kind is ItemPictureKind {
    return kind !== 'washer' && kind !== 'dryer';
}

/** What only a product has: its unit, what is on the shelf when it is added, and when it is low. */
function Stock({
    id,
    item,
    hasVariants,
    errors,
}: {
    id: string;
    item?: CatalogueItem;
    /** Each has units and a low level of its own. */
    hasVariants: boolean;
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
            {!item && !hasVariants && (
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
            {!hasVariants && (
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
            )}
        </div>
    );
}
