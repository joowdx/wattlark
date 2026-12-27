import { PlusIcon, Trash2Icon } from 'lucide-react';
import { useRef, useState } from 'react';
import Picture from '@/components/Picture';
import { Button } from '@/components/ui/button';
import {
    Command,
    CommandEmpty,
    CommandGroup,
    CommandInput,
    CommandItem,
    CommandList,
} from '@/components/ui/command';
import {
    Field as FieldRow,
    FieldDescription,
    FieldError,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import {
    Popover,
    PopoverContent,
    PopoverTrigger,
} from '@/components/ui/popover';
import { Switch } from '@/components/ui/switch';
import { amountText } from '@/lib/packs';
import { amountOf, isNothing, newUse } from '@/lib/usesForm';
import type { DraftUse, VariantRow } from '@/lib/usesForm';
import type { CatalogueItem } from '@/types';

type Errors = Partial<Record<string, string>>;

/** What a wash, a dry or a service uses each time it is sold (027 US1). */
export default function UsesField({
    id,
    items,
    uses,
    variants = [],
    onChange,
    sent,
    errors,
}: {
    id: string;
    /** The whole price list. */
    items: CatalogueItem[];
    uses: DraftUse[];
    /** The variants of the item, in the order in which they are sent. */
    variants?: VariantRow[];
    onChange: (uses: DraftUse[]) => void;
    /** What `errors` counts: they may have moved since they were sent. */
    sent: { uses: DraftUse[]; variants: VariantRow[] };
    errors: Errors;
}) {
    const rowId = (use: DraftUse) => `${id}-use-${use.item_id}`;
    const remove = (at: number) => {
        const after = uses[at + 1];
        document
            .getElementById(after ? `${rowId(after)}-remove` : `${id}-add-use`)
            ?.focus();
        onChange(uses.filter((_, i) => i !== at));
    };

    return (
        <FieldSet className="min-w-0 gap-3">
            <FieldLegend variant="label" className="mb-0">
                Uses
            </FieldLegend>
            <FieldDescription>
                What the shop puts in each time. It leaves the stock with the
                sale. The customer does not see it.
            </FieldDescription>
            <ul className="flex flex-col gap-4 empty:hidden">
                {uses.map((use, at) => {
                    const product = items.find((i) => i.id === use.item_id);

                    return (
                        product && (
                            <UseRow
                                key={use.item_id}
                                id={rowId(use)}
                                product={product}
                                use={use}
                                variants={variants}
                                errors={errorsOf(
                                    errors,
                                    sent.uses.findIndex(
                                        (s) => s.item_id === use.item_id,
                                    ),
                                    sent.variants,
                                )}
                                onChange={(to) =>
                                    onChange(
                                        uses.map((u) =>
                                            u === use ? { ...u, ...to } : u,
                                        ),
                                    )
                                }
                                onRemove={() => remove(at)}
                            />
                        )
                    );
                })}
            </ul>
            <PickProduct
                id={`${id}-add-use`}
                products={items.filter(
                    (item) =>
                        item.kind === 'product' &&
                        item.active &&
                        !uses.some((u) => u.item_id === item.id),
                )}
                onPick={(product) => {
                    const use = newUse(product.id);
                    onChange([...uses, use]);

                    return rowId(use);
                }}
            />
            {/* What is typed here counts for the question before the form is thrown away. */}
            <input type="hidden" name="uses" value={JSON.stringify(uses)} />
        </FieldSet>
    );
}

/** What the server said about the use at `index`. */
type UseErrors = {
    first?: string;
    /** Of the amount for all, or of the amounts together. */
    whole: boolean;
    variant: (of: VariantRow) => boolean;
};

function errorsOf(
    errors: Errors,
    index: number,
    variants: VariantRow[],
): UseErrors {
    const at = `uses.${index}`;
    const whole = errors[`${at}.amount`] ?? errors[`${at}.amounts`];
    const each = Object.keys(errors).find((k) =>
        k.startsWith(`${at}.amounts.`),
    );

    return {
        first: errors[`${at}.item_id`] ?? whole ?? (each && errors[each]),
        whole: whole !== undefined,
        variant: ({ key }) => {
            const place = variants.findIndex((v) => v.key === key);

            return errors[`${at}.amounts.${place}`] !== undefined;
        },
    };
}

function UseRow({
    id,
    product,
    use,
    variants,
    errors,
    onChange,
    onRemove,
}: {
    id: string;
    product: CatalogueItem;
    use: DraftUse;
    variants: VariantRow[];
    errors: UseErrors;
    onChange: (to: Partial<DraftUse>) => void;
    onRemove: () => void;
}) {
    const { name, unit } = product;
    const describedBy = errors.first && `${id}-error`;
    const forAll = (
        <Amount
            id={id}
            label={`Amount of ${name}`}
            unit={unit}
            value={use.amount}
            invalid={errors.whole}
            describedBy={describedBy}
            onChange={(amount) => onChange({ amount })}
        />
    );

    return (
        <li className="flex flex-col gap-2">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                <Picture
                    kind="product"
                    icon={product.icon}
                    colour={product.colour}
                    size={44}
                />
                <div className="min-w-0 flex-1">
                    <p className="font-semibold wrap-anywhere">{name}</p>
                    <p className="text-sm text-muted-foreground">
                        {amountText(product.on_hand ?? 0, unit)} on hand
                    </p>
                </div>
                {variants.length === 0 && (
                    <div className="phone:order-last phone:w-full phone:pl-14">
                        {forAll}
                    </div>
                )}
                <Button
                    id={`${id}-remove`}
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-label={`Remove ${name}`}
                    onClick={onRemove}
                >
                    <Trash2Icon />
                </Button>
            </div>
            {variants.length > 0 && (
                <div className="flex flex-col gap-2 pl-14">
                    <FieldRow
                        orientation="horizontal"
                        className="w-auto gap-3 self-start"
                    >
                        <Switch
                            id={`${id}-same`}
                            checked={use.same}
                            onCheckedChange={(same) => onChange({ same })}
                        />
                        <FieldLabel
                            htmlFor={`${id}-same`}
                            className="min-h-11 items-center font-normal"
                        >
                            Same for all
                            <span className="sr-only">, {name}</span>
                        </FieldLabel>
                    </FieldRow>
                    {use.same
                        ? forAll
                        : variants.map(
                              (variant) =>
                                  !variant.off && (
                                      <VariantAmount
                                          key={variant.key}
                                          id={`${id}-${variant.key}`}
                                          product={product}
                                          variant={variant.name}
                                          value={amountOf(use, variant)}
                                          invalid={
                                              errors.whole ||
                                              errors.variant(variant)
                                          }
                                          describedBy={describedBy}
                                          onChange={(amount) =>
                                              onChange({
                                                  each: {
                                                      ...use.each,
                                                      [variant.key]: amount,
                                                  },
                                              })
                                          }
                                      />
                                  ),
                          )}
                </div>
            )}
            <FieldError id={`${id}-error`} className="pl-14 font-semibold">
                {errors.first}
            </FieldError>
        </li>
    );
}

type AmountProps = {
    id: string;
    value: string;
    invalid: boolean;
    describedBy?: string;
    onChange: (value: string) => void;
};

/** What one variant uses, which can be nothing. */
function VariantAmount({
    product,
    variant,
    ...amount
}: AmountProps & { product: CatalogueItem; variant: string }) {
    return (
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
            <FieldLabel
                htmlFor={amount.id}
                className="w-20 font-normal wrap-anywhere"
            >
                {variant}
            </FieldLabel>
            <Amount
                {...amount}
                label={`Amount of ${product.name} for ${variant}`}
                unit={product.unit}
            />
            {isNothing(amount.value) && (
                <span className="text-sm text-muted-foreground">Not used</span>
            )}
        </div>
    );
}

function Amount({
    id,
    label,
    unit,
    value,
    invalid,
    describedBy,
    onChange,
}: AmountProps & { label: string; unit: string | null }) {
    return (
        <FieldRow orientation="horizontal" className="w-auto gap-2">
            <Input
                id={id}
                aria-label={unit ? `${label}, in ${unit}` : label}
                inputMode="numeric"
                autoComplete="off"
                value={value}
                aria-invalid={invalid || undefined}
                aria-describedby={describedBy}
                onChange={(e) => onChange(e.target.value)}
                className="w-24 text-right tabular-nums"
            />
            <span aria-hidden="true" className="min-w-12 text-muted-foreground">
                {unit}
            </span>
        </FieldRow>
    );
}

/** Keeps the products whose name contains what is typed, in the order given. */
const matches = (_: string, search: string, [name]: string[] = []) =>
    name.toLowerCase().includes(search.trim().toLowerCase()) ? 1 : 0;

/** The products of the shop, searched by typing. */
function PickProduct({
    id,
    products,
    onPick,
}: {
    id: string;
    products: CatalogueItem[];
    /** Adds it, and gives the id of the field that has the focus next. */
    onPick: (product: CatalogueItem) => string;
}) {
    const [open, setOpen] = useState(false);
    const next = useRef<string>(undefined);

    return (
        <Popover modal open={open} onOpenChange={setOpen}>
            <PopoverTrigger asChild>
                <Button
                    id={id}
                    type="button"
                    variant="outline"
                    className="self-start"
                >
                    <PlusIcon data-icon="inline-start" />
                    Add a product
                </Button>
            </PopoverTrigger>
            <PopoverContent
                align="start"
                className="w-80 max-w-[calc(100vw-2rem)] p-0"
                onCloseAutoFocus={(e) => {
                    const field =
                        next.current && document.getElementById(next.current);
                    next.current = undefined;

                    if (field) {
                        e.preventDefault();
                        field.focus();
                    }
                }}
            >
                <Command label="Products" filter={matches}>
                    <CommandInput placeholder="Search…" />
                    <CommandList>
                        <CommandEmpty>Nothing matches.</CommandEmpty>
                        <CommandGroup>
                            {products.map((product) => (
                                <CommandItem
                                    key={product.id}
                                    value={product.id}
                                    keywords={[product.name]}
                                    className="min-h-11 gap-3"
                                    onSelect={() => {
                                        next.current = onPick(product);
                                        setOpen(false);
                                    }}
                                >
                                    <Picture
                                        kind="product"
                                        icon={product.icon}
                                        colour={product.colour}
                                        size={28}
                                    />
                                    <span className="min-w-0 wrap-anywhere">
                                        {product.name}
                                    </span>
                                    <span className="ml-auto text-muted-foreground">
                                        {product.unit}
                                    </span>
                                </CommandItem>
                            ))}
                        </CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    );
}
