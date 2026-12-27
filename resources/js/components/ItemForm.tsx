import { useRef, useState } from 'react';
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
import QueueField from '@/components/queues/QueueField';
import SoldField from '@/components/SoldField';
import StockFields from '@/components/StockFields';
import { FieldDescription } from '@/components/ui/field';
import ItemUses from '@/components/uses/ItemUses';
import UsedBy from '@/components/uses/UsedBy';
import VariantFields from '@/components/variants/VariantFields';
import { useSupplies } from '@/hooks/useSupplies';
import { useVariantDraft } from '@/hooks/useVariantDraft';
import { startingAsks } from '@/lib/asks';
import { ITEM_KINDS } from '@/lib/labels';
import { draft, sentParts, separately, typedMinor } from '@/lib/packages';
import type { DraftPart } from '@/lib/packages';
import { catalogueItems as routes, itemVariants } from '@/lib/routes';
import { canBeAddOn, hasWay, startingWay, wayOf } from '@/lib/soldAs';
import { cn } from '@/lib/utils';
import type { Family } from '@/lib/variants';
import type {
    Asked,
    CatalogueItem,
    ItemKind,
    PictureChoices,
    QueueName,
} from '@/types';

/** Adds an item to the price list, or changes `item`, over the page. */
export default function ItemForm({
    shopId,
    kinds,
    queues,
    pictures,
    suggestedColour,
    items,
    families,
    currency,
    item,
    onOpen,
    onAdded,
    onClose,
}: {
    shopId: string;
    kinds: ItemKind[];
    /** Those in use, which a service can go to. */
    queues: QueueName[];
    pictures: PictureChoices;
    suggestedColour: number;
    /** The whole price list, for what a package can have in it. */
    items: CatalogueItem[];
    families: Family[];
    currency: string;
    /** One of its variants when it has them: the form is for all of them. */
    item?: CatalogueItem;
    /** Opens the form of another item in place of this one. */
    onOpen: (item: CatalogueItem) => void;
    /** Called when a new item was saved, before the form closes. */
    onAdded?: () => void;
    onClose: () => void;
}) {
    // The page behind may bring the item again while the form is open: the form keeps its own.
    const [start] = useState(item);
    const [family] = useState(() =>
        families.find(({ id }) => id === item?.family),
    );
    const [kind, setKind] = useState<ItemKind>(
        start?.kind ?? (kinds.includes('package') ? 'package' : kinds[0]),
    );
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
    const [queue, setQueue] = useState(start?.queue_id ?? null);
    const id = start ? `item-${start.id}` : 'item';
    const isPackage = kind === 'package';
    const [parts, setParts] = useState(() => (start?.parts ?? []).map(draft));
    const [way, setWay] = useState(() =>
        start ? wayOf(start) : startingWay(kind),
    );
    const isSold = way.sold !== 'not_sold';
    const [addOns, setAddOns] = useState(start?.add_ons ?? []);
    const [refused, setRefused] = useState<{
        parts: DraftPart[];
        addOns: string[];
    }>({ parts: [], addOns: [] });
    const [stored] = useState(() =>
        family
            ? items.filter((i) => i.family === family.id)
            : start
              ? [start]
              : [],
    );
    const variants = useVariantDraft(stored, family, {
        can: hasWay(kind),
        isProduct: kind === 'product',
        priced: isSold,
    });
    const supplies = useSupplies(stored, kind, variants, parts);
    /** What this try to save opens after it. */
    const next = useRef<CatalogueItem>(undefined);
    const name = family?.name ?? start?.name;
    // An item that has variants, or gets them, is saved with all of them.
    const update = family || variants.on ? itemVariants.update : routes.update;
    const sum = isPackage ? separately(parts, items) : 0;
    // Null while the price of a package follows the sum of its parts.
    const [typed, setTyped] = useState(() =>
        start?.price && start.price.minor !== sum
            ? priceText(start.price.minor)
            : null,
    );
    const price = typed ?? (sum > 0 ? priceText(sum) : '');
    const differs = sum > 0 && typedMinor(price) !== sum;
    // One without it has nothing beside its picture but its name.
    const hasPrice = isSold && !variants.on;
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
                        ...supplies.body(),
                    }),
                }}
                onRefused={() => {
                    setRefused({ parts, addOns });
                    variants.onRefused();
                    supplies.onRefused();
                }}
                onSaved={() => {
                    if (!start) {
                        onAdded?.();
                    }

                    if (next.current) {
                        onOpen(next.current);
                    } else {
                        onClose();
                    }
                }}
                onFinished={() => {
                    next.current = undefined;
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
                                        setQueue(null);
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
                                    hasPrice ? 'w-[10.65rem]' : 'w-19',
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
                                {hasPrice && (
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
                        {kind !== 'product' && (
                            <ItemUses
                                id={id}
                                supplies={supplies}
                                parts={isPackage ? parts : undefined}
                                variants={variants.rows}
                                rows={stored}
                                items={items}
                                onSaveAndOpen={(box) => {
                                    next.current = box;
                                }}
                                errors={errors}
                            />
                        )}
                        {kind === 'product' && (
                            <StockFields
                                id={id}
                                item={start}
                                isSold={isSold}
                                hasVariants={variants.on}
                                pack={supplies.pack}
                                onPack={supplies.setPack}
                                errors={errors}
                            />
                        )}
                        {hasWay(kind) && (
                            <SoldField
                                id={id}
                                kind={kind}
                                way={way}
                                onChange={setWay}
                                errors={errors}
                            />
                        )}
                        {start && kind === 'product' && (
                            <UsedBy
                                id={id}
                                products={stored}
                                family={family?.name}
                                items={items}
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
                            onChange={setAsked}
                            errors={errors}
                        />
                        {kind === 'service' && (
                            <QueueField
                                id={`${id}-queue`}
                                queues={queues}
                                value={queue}
                                forVariants={variants.on}
                                onPick={setQueue}
                                error={errors.queue_id}
                            />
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
                                {isSold &&
                                    'A new price applies to sales from then on; past sales keep theirs. '}
                                {ITEM_KINDS[start.kind]} stays as it is. To sell
                                it as another kind, retire it and add a new
                                item.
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
