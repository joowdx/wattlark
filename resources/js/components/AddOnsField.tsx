import { CheckIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import type { ReactNode } from 'react';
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
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import {
    Popover,
    PopoverContent,
    PopoverTrigger,
} from '@/components/ui/popover';
import NotForValues from '@/components/variants/NotForValues';
import { useFocusOnceDrawn } from '@/hooks/useFocusOnceDrawn';
import { matches } from '@/lib/search';
import type { DraftOption, NotFor } from '@/lib/variantDraft';
import type { CatalogueItem } from '@/types';

/** What a customer can take with an item, each at its own price, in the owner's order (024 US1). */
export default function AddOnsField({
    id,
    items,
    pickable,
    offered,
    onChange,
    sent,
    errors,
    variants,
}: {
    id: string;
    /** The whole price list. */
    items: CatalogueItem[];
    /** Those of `items` that can be an add-on of this one. */
    pickable: CatalogueItem[];
    /** The ids of its add-ons. */
    offered: string[];
    onChange: (offered: string[]) => void;
    /** The add-ons that `errors` counts: they may have moved since they were sent. */
    sent: string[];
    errors: Partial<Record<string, string>>;
    /** Of an item with variants: each add-on can be left out for some values. */
    variants?: {
        options: DraftOption[];
        notFor: NotFor;
        onNotFor: (notFor: NotFor) => void;
    };
}) {
    const focusOn = useFocusOnceDrawn();
    const rowId = (addOn: string) => `${id}-add-on-${addOn}`;
    const rows = offered.flatMap((o) => items.find((i) => i.id === o) ?? []);
    const remove = (gone: CatalogueItem) => {
        const next = rows[rows.indexOf(gone) + 1];
        focusOn(next ? `${rowId(next.id)}-remove` : `${id}-add-add-on`);
        onChange(offered.filter((o) => o !== gone.id));
    };
    const pick = (item: CatalogueItem) =>
        onChange(
            offered.includes(item.id)
                ? offered.filter((o) => o !== item.id)
                : [...offered, item.id],
        );

    return (
        <FieldSet className="min-w-0 gap-3">
            <FieldLegend variant="label" className="mb-0">
                Add-ons
            </FieldLegend>
            <FieldDescription>
                Extras a customer can take with it, each at its own price.
            </FieldDescription>
            <ul className="flex flex-col gap-3 empty:hidden">
                {rows.map((item) => (
                    <AddOn
                        key={item.id}
                        id={rowId(item.id)}
                        item={item}
                        error={errors[`add_ons.${sent.indexOf(item.id)}`]}
                        onRemove={() => remove(item)}
                    >
                        {variants && (
                            <NotForValues
                                addOn={item.name}
                                options={variants.options}
                                notFor={variants.notFor[item.id] ?? []}
                                describedBy={
                                    errors[`add_ons.${sent.indexOf(item.id)}`]
                                        ? `${rowId(item.id)}-error`
                                        : undefined
                                }
                                onChange={(values) =>
                                    variants.onNotFor({
                                        ...variants.notFor,
                                        [item.id]: values,
                                    })
                                }
                            />
                        )}
                    </AddOn>
                ))}
            </ul>
            {/* What the overlay compares before it closes; the form sends the ids themselves. */}
            <input
                type="hidden"
                name="add_ons"
                value={JSON.stringify(offered)}
            />
            <FieldError className="font-semibold">{errors.add_ons}</FieldError>
            {/* Modal, or the list would not scroll over the form's own overlay. */}
            <Popover modal>
                <PopoverTrigger asChild>
                    <Button
                        id={`${id}-add-add-on`}
                        type="button"
                        variant="outline"
                        className="self-start"
                        disabled={pickable.length === 0}
                    >
                        <PlusIcon data-icon="inline-start" />
                        Add an add-on
                    </Button>
                </PopoverTrigger>
                <PopoverContent
                    align="start"
                    aria-label="Items to offer as add-ons"
                    className="w-80 max-w-[calc(100vw-2rem)] p-0"
                >
                    <PickList items={pickable} picked={offered} onPick={pick} />
                </PopoverContent>
            </Popover>
        </FieldSet>
    );
}

function AddOn({
    id,
    item,
    error,
    onRemove,
    children,
}: {
    id: string;
    item: CatalogueItem;
    error?: string;
    onRemove: () => void;
    children?: ReactNode;
}) {
    return (
        <li>
            <FieldRow
                data-invalid={error ? true : undefined}
                className="w-auto gap-1.5"
            >
                <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                    <Picture
                        kind={item.kind}
                        icon={item.icon}
                        colour={item.colour}
                        size={44}
                    />
                    <div className="min-w-0 flex-1">
                        <p className="font-semibold wrap-anywhere">
                            {item.name}
                        </p>
                        <p className="text-sm text-muted-foreground">
                            {item.price?.text}
                        </p>
                    </div>
                    {children}
                    <Button
                        id={`${id}-remove`}
                        type="button"
                        variant="ghost"
                        size="icon"
                        aria-label={`Remove ${item.name}`}
                        aria-describedby={error ? `${id}-error` : undefined}
                        onClick={onRemove}
                    >
                        <Trash2Icon />
                    </Button>
                </div>
                <FieldError id={`${id}-error`} className="font-semibold">
                    {error}
                </FieldError>
            </FieldRow>
        </li>
    );
}

/** Stays open, so that several are picked one after the other. */
function PickList({
    items,
    picked,
    onPick,
}: {
    items: CatalogueItem[];
    picked: string[];
    onPick: (item: CatalogueItem) => void;
}) {
    return (
        <Command label="Search" filter={matches}>
            <CommandInput placeholder="Search…" />
            <CommandList>
                <CommandEmpty>Nothing matches.</CommandEmpty>
                <CommandGroup>
                    {items.map((item) => (
                        <CommandItem
                            key={item.id}
                            value={item.id}
                            keywords={[item.name]}
                            aria-checked={picked.includes(item.id)}
                            className="min-h-11 gap-3 text-base"
                            onSelect={() => onPick(item)}
                        >
                            <Picture
                                kind={item.kind}
                                icon={item.icon}
                                colour={item.colour}
                                size={28}
                            />
                            <span className="min-w-0 wrap-anywhere">
                                {item.name}
                            </span>
                            <span className="ml-auto text-muted-foreground tabular-nums">
                                {item.price?.text}
                            </span>
                            <CheckIcon
                                className={
                                    picked.includes(item.id)
                                        ? 'text-foreground'
                                        : 'invisible'
                                }
                            />
                        </CommandItem>
                    ))}
                </CommandGroup>
            </CommandList>
        </Command>
    );
}
