import { ChevronDownIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useEffect, useRef } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import Picture from '@/components/Picture';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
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
import { moneyText } from '@/lib/money';
import {
    difference,
    draft,
    emptyChoice,
    fixedPart,
    isChoice,
    sentParts,
    ticked,
} from '@/lib/packages';
import type { ChoicePart, DraftPart } from '@/lib/packages';
import type { CatalogueItem, ItemKind, PackagePart } from '@/types';

type Errors = Partial<Record<string, string>>;

/** Under a package's own price, while it is not what the items cost separately. */
export function PriceDifference({
    id,
    sum,
    price,
    currency,
    onUseSum,
}: {
    id: string;
    sum: number;
    price: number | null;
    currency: string;
    onUseSum: () => void;
}) {
    return (
        <div className="flex flex-wrap items-center justify-between gap-3">
            <p
                id={id}
                className="min-w-60 flex-1 text-sm text-muted-foreground"
            >
                {difference(sum, price, currency)}
            </p>
            <Button type="button" variant="outline" onClick={onUseSum}>
                Use {moneyText(sum, currency)}
            </Button>
        </div>
    );
}

/** What a package can have in it, in the order in which it is offered. */
const KINDS: ItemKind[] = ['washer', 'dryer', 'service', 'product'];

/** What is in a package: items of the price list and choices between them, each with how many. */
export default function PackageFields({
    id,
    items: list,
    parts,
    onChange,
    sent,
    errors,
}: {
    id: string;
    /** The whole price list. */
    items: CatalogueItem[];
    parts: DraftPart[];
    onChange: (parts: DraftPart[]) => void;
    /** The parts that `errors` counts: they may have moved since they were sent. */
    sent: DraftPart[];
    errors: Errors;
}) {
    const focusOn = useFocusOnceDrawn();
    const items = KINDS.flatMap((kind) => list.filter((i) => i.kind === kind));
    const taken = items.filter((item) =>
        parts.some((p) => !isChoice(p) && has(p, item)),
    );
    const free = items.filter((item) => item.active && !taken.includes(item));
    const pickable = items.filter(canBePicked);
    const next: CatalogueItem | undefined =
        free.find((item) => !taken.some((t) => t.kind === item.kind)) ??
        free[0];
    const errorsOf = (part: DraftPart): Errors => {
        const index = sent.findIndex((s) => s.key === part.key);
        const at = `parts.${index}`;
        // Of a choice without a name the server says so of the whole part.
        const unnamed = sent[index]?.name?.trim() === '';

        return {
            item: unnamed ? undefined : errors[at],
            name: unnamed ? errors[at] : errors[`${at}.name`],
            quantity: errors[`${at}.quantity`],
        };
    };
    const partId = (part: DraftPart) => `${id}-part-${part.key}`;
    const add = (part: PackagePart) => {
        const added = draft(part);
        focusOn(`${partId(added)}-${isChoice(added) ? 'name' : 'item'}`);
        onChange([...parts, added]);
    };
    const remove = (at: number) => {
        const after = parts[at + 1];
        const adds = [`${id}-add-part`, `${id}-add-choice`];

        if (after) {
            focusOn(`${partId(after)}-remove`);
        } else {
            focusOn(...(isChoice(parts[at]) ? adds.reverse() : adds));
        }

        onChange(parts.filter((_, i) => i !== at));
    };
    const fieldsOf = (part: DraftPart, at: number) => {
        const shared = {
            id: partId(part),
            errors: errorsOf(part),
            onChange: (changed: Partial<PackagePart>) =>
                onChange(
                    parts.map((p) => (p === part ? { ...p, ...changed } : p)),
                ),
            onRemove: () => remove(at),
        };

        return isChoice(part) ? (
            <ChoiceFields
                key={part.key}
                {...shared}
                label={`Choice ${at + 1}`}
                part={part}
                items={items.filter(
                    (item) =>
                        part.items.includes(item.id) || pickable.includes(item),
                )}
            />
        ) : (
            <FixedPart
                key={part.key}
                {...shared}
                label={`Item ${at + 1}`}
                part={part}
                items={items.filter(
                    (item) => has(part, item) || free.includes(item),
                )}
            />
        );
    };

    return (
        <FieldSet className="min-w-0 gap-3">
            <FieldLegend variant="label" className="mb-0">
                What is in it
            </FieldLegend>
            {parts.length === 0 && (
                <FieldDescription>
                    Nothing yet. Add at least two things.
                </FieldDescription>
            )}
            <ul className="flex flex-col gap-2.5 empty:hidden">
                {parts.map(fieldsOf)}
            </ul>
            {/* What the overlay compares before it closes; the form sends the parts themselves. */}
            <input
                type="hidden"
                name="parts"
                value={JSON.stringify(sentParts(parts))}
            />
            <FieldError className="font-semibold">{errors.parts}</FieldError>
            <div className="flex flex-wrap gap-2">
                <Button
                    id={`${id}-add-part`}
                    type="button"
                    variant="outline"
                    disabled={!next}
                    onClick={() => next && add(fixedPart(next.id))}
                >
                    <PlusIcon data-icon="inline-start" />
                    Add an item
                </Button>
                <Button
                    id={`${id}-add-choice`}
                    type="button"
                    variant="outline"
                    disabled={pickable.length < 2}
                    onClick={() => add(emptyChoice())}
                >
                    <PlusIcon data-icon="inline-start" />
                    Add a choice
                </Button>
            </div>
            <FieldDescription>
                A choice lets the attendant pick, like which detergent. The
                price stays the same.
            </FieldDescription>
        </FieldSet>
    );
}

/** Whether a new choice offers it: a product or a service that is not only an add-on (024 AS4-1). */
const canBePicked = ({ active, kind, sold }: CatalogueItem) =>
    active && (kind === 'product' || kind === 'service') && sold !== 'add_on';

const has = (part: DraftPart, item: CatalogueItem) => part.usual === item.id;

/** Moves the focus to the first element that takes it, of those the next drawing brings or keeps. */
function useFocusOnceDrawn() {
    const wanted = useRef<string[]>([]);

    useEffect(() => {
        wanted.current.some((id) => {
            document.getElementById(id)?.focus();

            return document.activeElement?.id === id;
        });
        wanted.current = [];
    });

    return (...ids: string[]) => {
        wanted.current = ids;
    };
}

type PartProps = {
    id: string;
    label: string;
    errors: Errors;
    onChange: (changed: Partial<PackagePart>) => void;
    onRemove: () => void;
};

function FixedPart({
    id,
    label,
    part,
    items,
    errors,
    onChange,
    onRemove,
}: PartProps & {
    part: DraftPart;
    /** What it can be: its own item, and those not in the package yet. */
    items: CatalogueItem[];
}) {
    const item = items.find((i) => has(part, i));
    const name = item?.name ?? '';

    return (
        <li>
            <FieldRow
                data-invalid={errors.item || errors.quantity ? true : undefined}
                className="w-auto gap-1.5"
            >
                <div className="flex flex-wrap items-center gap-2">
                    {item && (
                        <Picture
                            kind={item.kind}
                            icon={item.icon}
                            colour={item.colour}
                            size={44}
                        />
                    )}
                    <div className="min-w-32 flex-1">
                        <FieldLabel htmlFor={`${id}-item`} className="sr-only">
                            {label}
                        </FieldLabel>
                        <Choice
                            id={`${id}-item`}
                            className="w-full"
                            value={part.usual ?? ''}
                            onValueChange={(chosen) =>
                                onChange(fixedPart(chosen, part.quantity))
                            }
                            options={items.map((i) => ({
                                value: i.id,
                                label: `${i.name} · ${i.price.text}`,
                            }))}
                            aria-invalid={errors.item ? true : undefined}
                            aria-describedby={
                                errors.item ? `${id}-item-error` : undefined
                            }
                        />
                    </div>
                    <Quantity
                        id={id}
                        of={name}
                        part={part}
                        invalid={!!errors.quantity}
                        onChange={onChange}
                    />
                    <Remove id={id} name={name} onRemove={onRemove} />
                </div>
                <PartError id={`${id}-item`}>{errors.item}</PartError>
                <PartError id={`${id}-quantity`}>{errors.quantity}</PartError>
            </FieldRow>
        </li>
    );
}

/** A choice: its name, how many, the items to pick from and the usual one (018 AS3-1). */
function ChoiceFields({
    id,
    label,
    part,
    items,
    errors,
    onChange,
    onRemove,
}: PartProps & {
    part: ChoicePart;
    /** What can be ticked. */
    items: CatalogueItem[];
}) {
    const called = part.name.trim() || 'this choice';
    const chosen = items.filter((p) => part.items.includes(p.id));

    return (
        <li>
            <FieldSet className="min-w-0 gap-3 rounded-lg border p-3">
                <FieldLegend className="sr-only">{label}</FieldLegend>
                <FieldRow
                    data-invalid={
                        errors.name || errors.quantity ? true : undefined
                    }
                    className="w-auto gap-1.5"
                >
                    <div className="flex flex-wrap items-end gap-2">
                        <Field
                            id={`${id}-name`}
                            label="Name of the choice"
                            placeholder="Like Detergent"
                            autoComplete="off"
                            className="min-w-32 flex-1"
                            value={part.name}
                            onChange={(e) => onChange({ name: e.target.value })}
                            aria-invalid={errors.name ? true : undefined}
                            aria-describedby={
                                errors.name ? `${id}-name-error` : undefined
                            }
                        />
                        <Quantity
                            id={id}
                            of={called}
                            part={part}
                            invalid={!!errors.quantity}
                            onChange={onChange}
                        />
                        <Remove id={id} name={called} onRemove={onRemove} />
                    </div>
                    <PartError id={`${id}-name`}>{errors.name}</PartError>
                    <PartError id={`${id}-quantity`}>
                        {errors.quantity}
                    </PartError>
                </FieldRow>
                <div className="grid grid-cols-2 items-start gap-2 phone:grid-cols-1">
                    <Field
                        id={`${id}-products`}
                        label="Items to pick from"
                        error={errors.item}
                        className="min-w-0"
                    >
                        <ItemTicks
                            id={`${id}-products`}
                            items={items}
                            chosen={chosen}
                            invalid={!!errors.item}
                            onTick={(ids) => onChange(ticked(ids, part.usual))}
                        />
                    </Field>
                    <Field
                        id={`${id}-usual`}
                        label="The usual one"
                        className="min-w-0"
                    >
                        <Choice
                            id={`${id}-usual`}
                            className="w-full"
                            disabled={chosen.length === 0}
                            value={part.usual ?? ''}
                            onValueChange={(usual) => onChange({ usual })}
                            options={chosen.map((p) => ({
                                value: p.id,
                                label: p.name,
                            }))}
                        />
                    </Field>
                </div>
            </FieldSet>
        </li>
    );
}

/** The items of a choice, ticked in a list that opens over the form. */
function ItemTicks({
    id,
    items,
    chosen,
    invalid,
    onTick,
}: {
    id: string;
    items: CatalogueItem[];
    chosen: CatalogueItem[];
    invalid: boolean;
    onTick: (ids: string[]) => void;
}) {
    const tick = (item: CatalogueItem, on: boolean) =>
        onTick(
            items
                .filter((p) => (p === item ? on : chosen.includes(p)))
                .map((p) => p.id),
        );

    return (
        // Modal, or the list would not scroll over the form's own overlay.
        <Popover modal>
            <PopoverTrigger asChild>
                <Button
                    id={id}
                    type="button"
                    variant="outline"
                    className="min-h-12.5 w-full justify-between rounded-md px-3.5 font-normal aria-invalid:border-destructive"
                    aria-invalid={invalid || undefined}
                    aria-describedby={
                        invalid ? `${id}-error ${id}-ticked` : `${id}-ticked`
                    }
                >
                    <span id={`${id}-ticked`} className="truncate">
                        {chosen.map((p) => p.name).join(', ') ||
                            'Tick two or more'}
                    </span>
                    <ChevronDownIcon data-icon="inline-end" />
                </Button>
            </PopoverTrigger>
            <PopoverContent
                align="start"
                aria-label="Items to pick from"
                className="max-h-(--radix-popover-content-available-height) w-(--radix-popover-trigger-width) min-w-60 overflow-y-auto p-1.5"
            >
                {items.map((p) => (
                    <FieldRow
                        key={p.id}
                        orientation="horizontal"
                        className="gap-3 rounded-sm px-2 hover:bg-accent"
                    >
                        <Checkbox
                            id={`${id}-${p.id}`}
                            className="size-5"
                            checked={chosen.includes(p)}
                            onCheckedChange={(on) => tick(p, on === true)}
                        />
                        <FieldLabel
                            htmlFor={`${id}-${p.id}`}
                            className="min-h-11 min-w-0 flex-1 items-center font-normal"
                        >
                            <Picture
                                kind={p.kind}
                                icon={p.icon}
                                colour={p.colour}
                                size={28}
                            />
                            <span className="min-w-0 wrap-anywhere">
                                {p.name}
                            </span>{' '}
                            <span className="ml-auto text-muted-foreground tabular-nums">
                                {p.price.text}
                            </span>
                        </FieldLabel>
                    </FieldRow>
                ))}
            </PopoverContent>
        </Popover>
    );
}

function Quantity({
    id,
    of,
    part,
    invalid,
    onChange,
}: {
    id: string;
    of: string;
    part: PackagePart;
    invalid: boolean;
    onChange: PartProps['onChange'];
}) {
    return (
        <Input
            aria-label={`How many of ${of}`}
            inputMode="numeric"
            autoComplete="off"
            className="w-14 shrink-0 text-center tabular-nums"
            value={part.quantity || ''}
            onChange={(e) =>
                onChange({ quantity: Number.parseInt(e.target.value, 10) || 0 })
            }
            aria-invalid={invalid || undefined}
            aria-describedby={invalid ? `${id}-quantity-error` : undefined}
        />
    );
}

function Remove({
    id,
    name,
    onRemove,
}: {
    id: string;
    name: string;
    onRemove: () => void;
}) {
    return (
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
    );
}

function PartError({ id, children }: { id: string; children?: string }) {
    return (
        <FieldError id={`${id}-error`} className="font-semibold">
            {children}
        </FieldError>
    );
}
