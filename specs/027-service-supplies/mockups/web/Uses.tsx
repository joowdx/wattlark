import { PlusIcon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';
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
import { ThingPicture, products, thing, units } from './data';
import type { Thing, Use } from './data';

/** What the owner types: empty while there is nothing in the field. */
export type Draft = {
    id: string;
    same: boolean;
    amount: string;
    each: Record<string, string>;
};

const texts = (each: Record<string, number>) =>
    Object.fromEntries(Object.entries(each).map(([k, n]) => [k, String(n)]));
export const draftOf = (of: Thing, { id, amount, each }: Use): Draft => ({
    id,
    same: !each,
    amount: String(amount),
    each: texts(
        each ??
            Object.fromEntries(
                Object.keys(of.variants ?? {}).map((v) => [v, amount]),
            ),
    ),
});
export const useOf = ({ id, same, amount, each }: Draft): Use => ({
    id,
    amount: Number(amount) || 0,
    ...(!same && {
        each: Object.fromEntries(
            Object.entries(each).map(([k, n]) => [k, Number(n) || 0]),
        ),
    }),
});
const isAmount = (text: string, least: number) =>
    /^\d+$/.test(text) && Number(text) >= least && Number(text) <= 100_000;
export const problemOf = (d: Draft) => {
    if (
        d.same
            ? !isAmount(d.amount, 1)
            : !Object.values(d.each).every((n) => isAmount(n, 0))
    ) {
        return 'Type a whole number from 1 to 100,000.';
    }

    return !d.same && Object.values(d.each).every((n) => Number(n) === 0)
        ? 'At least one variant must use it. Remove it instead.'
        : undefined;
};

/** What an item uses each time it is sold (027 US1). */
export function UsesFields({
    of,
    drafts,
    tried,
    onChange,
}: {
    of: Thing;
    drafts: Draft[];
    tried: boolean;
    onChange: (drafts: Draft[]) => void;
}) {
    const change = (id: string, to: Partial<Draft>) =>
        onChange(drafts.map((d) => (d.id === id ? { ...d, ...to } : d)));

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
                {drafts.map((d) => {
                    const t = thing(d.id);
                    const problem = tried ? problemOf(d) : undefined;
                    const amount = (
                        id: string,
                        label: string,
                        value: string,
                        onValue: (value: string) => void,
                    ) => (
                        <Amount
                            key={id}
                            id={id}
                            label={label}
                            unit={t.unit!}
                            value={value}
                            invalid={!!problem}
                            describedBy={problem && `${d.id}-error`}
                            onChange={onValue}
                        />
                    );

                    return (
                        <li key={d.id} className="flex flex-col gap-2">
                            <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                                <ThingPicture of={t} size={44} />
                                <div className="min-w-0 flex-1">
                                    <p className="font-semibold wrap-anywhere">
                                        {t.name}
                                    </p>
                                    <p className="text-sm text-muted-foreground">
                                        {units(t.onHand!, t)} on hand
                                    </p>
                                </div>
                                {!of.variants && (
                                    <div className="phone:order-last phone:w-full phone:pl-14">
                                        {amount(
                                            `use-${d.id}`,
                                            `Amount of ${t.name}`,
                                            d.amount,
                                            (v) => change(d.id, { amount: v }),
                                        )}
                                    </div>
                                )}
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    aria-label={`Remove ${t.name}`}
                                    onClick={() =>
                                        onChange(drafts.filter((o) => o !== d))
                                    }
                                >
                                    <Trash2Icon />
                                </Button>
                            </div>
                            {of.variants && (
                                <div className="flex flex-col gap-2 pl-14">
                                    <FieldRow
                                        orientation="horizontal"
                                        className="w-auto gap-3 self-start"
                                    >
                                        <Switch
                                            id={`same-${d.id}`}
                                            checked={d.same}
                                            onCheckedChange={(same) =>
                                                change(d.id, { same })
                                            }
                                        />
                                        <FieldLabel
                                            htmlFor={`same-${d.id}`}
                                            className="min-h-11 items-center font-normal"
                                        >
                                            Same for all
                                        </FieldLabel>
                                    </FieldRow>
                                    {d.same ? (
                                        amount(
                                            `use-${d.id}`,
                                            `Amount of ${t.name}`,
                                            d.amount,
                                            (v) => change(d.id, { amount: v }),
                                        )
                                    ) : (
                                        <div className="grid gap-2">
                                            {Object.keys(of.variants).map(
                                                (v) => (
                                                    <div
                                                        key={v}
                                                        className="flex items-center gap-3"
                                                    >
                                                        <FieldLabel
                                                            htmlFor={`use-${d.id}-${v}`}
                                                            className="w-20 font-normal wrap-anywhere"
                                                        >
                                                            {v}
                                                        </FieldLabel>
                                                        {amount(
                                                            `use-${d.id}-${v}`,
                                                            `Amount of ${t.name} for ${v}`,
                                                            d.each[v] ?? '0',
                                                            (n) =>
                                                                change(d.id, {
                                                                    each: {
                                                                        ...d.each,
                                                                        [v]: n,
                                                                    },
                                                                }),
                                                        )}
                                                        {d.each[v] === '0' && (
                                                            <span className="text-sm text-muted-foreground">
                                                                Not used
                                                            </span>
                                                        )}
                                                    </div>
                                                ),
                                            )}
                                        </div>
                                    )}
                                </div>
                            )}
                            <FieldError
                                id={`${d.id}-error`}
                                className="pl-14 font-semibold"
                            >
                                {problem}
                            </FieldError>
                        </li>
                    );
                })}
            </ul>
            <PickProduct
                taken={drafts.map((d) => d.id)}
                onPick={(id) =>
                    onChange([...drafts, draftOf(of, { id, amount: 1 })])
                }
            />
        </FieldSet>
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
}: {
    id: string;
    label: string;
    unit: string;
    value: string;
    invalid: boolean;
    describedBy?: string;
    onChange: (value: string) => void;
}) {
    return (
        <span className="flex items-center gap-2">
            <Input
                id={id}
                aria-label={label}
                inputMode="numeric"
                autoComplete="off"
                value={value}
                aria-invalid={invalid || undefined}
                aria-describedby={describedBy}
                onChange={(e) => onChange(e.target.value)}
                className="w-24 text-right tabular-nums"
            />
            <span className="min-w-12 text-muted-foreground">{unit}</span>
        </span>
    );
}

/** The products of the shop, searched by typing. */
function PickProduct({
    taken,
    onPick,
}: {
    taken: string[];
    onPick: (id: string) => void;
}) {
    const [open, setOpen] = useState(false);

    return (
        <Popover modal open={open} onOpenChange={setOpen}>
            <PopoverTrigger asChild>
                <Button type="button" variant="outline" className="self-start">
                    <PlusIcon data-icon="inline-start" />
                    Add a product
                </Button>
            </PopoverTrigger>
            <PopoverContent
                align="start"
                className="w-80 max-w-[calc(100vw-2rem)] p-0"
            >
                <Command label="Products">
                    <CommandInput placeholder="Search…" />
                    <CommandList>
                        <CommandEmpty>Nothing matches.</CommandEmpty>
                        <CommandGroup>
                            {products()
                                .filter(
                                    (t) => !taken.includes(t.id) && !t.retired,
                                )
                                .map((t) => (
                                    <CommandItem
                                        key={t.id}
                                        value={t.name}
                                        className="min-h-11 gap-3"
                                        onSelect={() => {
                                            onPick(t.id);
                                            setOpen(false);
                                        }}
                                    >
                                        <ThingPicture of={t} size={28} />
                                        <span className="min-w-0 wrap-anywhere">
                                            {t.name}
                                        </span>
                                        <span className="ml-auto text-muted-foreground">
                                            {t.unit}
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
