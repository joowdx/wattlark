import { ArrowDownIcon, ArrowUpIcon, GripVerticalIcon, PlusIcon, XIcon } from 'lucide-react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import { Field as FieldRow, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Switch } from '@/components/ui/switch';
import { cn } from '@/lib/utils';
import { combined, howMany, key, minor, newOption } from './variants';
import type { Cell, Combination, DraftOption, DraftValue, Errors } from './variants';

const small = (name: string) => name.trim().toLowerCase();

/** The switch, the options with their values, and the table of all variants (025 US1, US4). */
export default function VariantFields({
    isProduct,
    on,
    locked,
    onSwitch,
    options,
    onOptions,
    asksPresent,
    cellOf,
    onCell,
    errors,
}: {
    isProduct: boolean;
    on: boolean;
    /** Variants were sold, so it cannot be turned off. */
    locked: boolean;
    onSwitch: (on: boolean) => void;
    options: DraftOption[];
    onOptions: (options: DraftOption[]) => void;
    asksPresent: boolean;
    cellOf: (c: Combination) => Cell;
    onCell: (changes: Record<string, Partial<Cell>>) => void;
    errors: Errors;
}) {
    const change = (of: DraftOption, to: Partial<DraftOption>) => onOptions(options.map((o) => (o === of ? { ...o, ...to } : o)));

    return (
        <>
            <div>
                <FieldRow orientation="horizontal">
                    <FieldLabel htmlFor="variants" className="min-h-11 flex-1 items-center">
                        Variants
                    </FieldLabel>
                    <Switch id="variants" checked={on} disabled={locked} onCheckedChange={onSwitch} aria-describedby="variants-hint" />
                </FieldRow>
                <FieldDescription id="variants-hint">{locked ? 'Stays on, because its variants were sold. Retire the ones you no longer sell.' : isProduct ? 'It comes in sizes, colours or types, each with its own price and stock.' : 'It comes in types, sizes or colours, each with its own price.'}</FieldDescription>
            </div>
            {on && (
                <>
                    {options.map((o, at) => (
                        <OptionFields key={o.key} of={o} at={at} asksPresent={asksPresent && !o.kept} errors={errors} onChange={(to) => change(o, to)} onRemove={options.length > 1 && !o.kept ? () => onOptions(options.filter((x) => x !== o)) : undefined} />
                    ))}
                    {options.length < 3 && (
                        <Button type="button" variant="outline" className="self-start" onClick={() => onOptions([...options, newOption()])}>
                            <PlusIcon data-icon="inline-start" />
                            Add another option
                        </Button>
                    )}
                    <VariantTable isProduct={isProduct} options={options} cellOf={cellOf} onCell={onCell} errors={errors} />
                </>
            )}
        </>
    );
}

/** One option: its name, its values in their order, and which of them the present variants have. */
function OptionFields({ of, at, asksPresent, errors, onChange, onRemove }: { of: DraftOption; at: number; asksPresent: boolean; errors: Errors; onChange: (to: Partial<DraftOption>) => void; onRemove?: () => void }) {
    const [typed, setTyped] = useState('');
    const [dragged, setDragged] = useState<number>();
    const [refused, setRefused] = useState<DraftValue>();
    const name = small(of.name) || 'value';
    const add = (text: string) => {
        const names = text.split(',').map((t) => t.trim()).filter(Boolean);
        onChange({ values: [...of.values, ...names.map((n) => ({ key: key(), name: n }))] });
        setTyped('');
    };
    const move = (from: number, to: number) => onChange({ values: of.values.toSpliced(from, 1).toSpliced(to, 0, of.values[from]) });
    const adding = `add-${of.key}`;

    return (
        <section aria-label={`Option ${at + 1}`} className="flex flex-col gap-4 rounded-lg border p-4 phone:p-3">
            <div className="flex items-end gap-2">
                <Field id={`option-${of.key}`} label={`Option ${at + 1}`} placeholder={['Like Size', 'Like Colour', 'Like Scent'][at]} autoComplete="off" value={of.name} onChange={(e) => onChange({ name: e.target.value })} error={errors[`option-${of.key}`]} className="min-w-0 flex-1" />
                {onRemove && (
                    <Button type="button" variant="outline" className="mb-0.5 min-h-11" aria-label={`Remove option ${at + 1}`} onClick={onRemove}>
                        Remove
                    </Button>
                )}
            </div>
            <div className="flex flex-col gap-1.5">
                <FieldLabel htmlFor={adding}>Values</FieldLabel>
                <ul className="flex flex-col gap-2 empty:hidden">
                    {of.values.map((v, i) => {
                        const id = `value-${v.key}`;
                        const error = errors[id] ?? (refused === v ? `${v.name} was sold already. Retire it instead.` : undefined);

                        return (
                            <li key={v.key} onDragOver={(e) => { e.preventDefault(); if (dragged !== undefined && dragged !== i) { move(dragged, i); setDragged(i); } }} onDrop={(e) => e.preventDefault()}>
                                <div className="flex items-center gap-1">
                                    <span draggable aria-hidden="true" onDragStart={() => setDragged(i)} onDragEnd={() => setDragged(undefined)} className="-ml-1 cursor-grab py-3 text-muted-foreground phone:hidden">
                                        <GripVerticalIcon className="size-5" />
                                    </span>
                                    <Input id={id} aria-label={`${of.name || 'Value'} ${i + 1}`} autoComplete="off" value={v.name} aria-invalid={error ? true : undefined} aria-describedby={error ? `${id}-error` : undefined} onChange={(e) => onChange({ values: of.values.map((x) => (x === v ? { ...x, name: e.target.value } : x)) })} className="flex-1" />
                                    <Button type="button" variant="ghost" size="icon" aria-label={`Move ${v.name} up`} disabled={i === 0} onClick={() => move(i, i - 1)}>
                                        <ArrowUpIcon />
                                    </Button>
                                    <Button type="button" variant="ghost" size="icon" aria-label={`Move ${v.name} down`} disabled={i === of.values.length - 1} onClick={() => move(i, i + 1)}>
                                        <ArrowDownIcon />
                                    </Button>
                                    <Button type="button" variant="ghost" size="icon" aria-label={`Remove ${v.name}`} onClick={() => (v.kept ? setRefused(v) : onChange({ values: of.values.filter((x) => x !== v) }))}>
                                        <XIcon />
                                    </Button>
                                </div>
                                <FieldError id={`${id}-error`} className="mt-1.5 font-semibold phone:ml-0 min-[821px]:ml-5">
                                    {error}
                                </FieldError>
                            </li>
                        );
                    })}
                </ul>
                <div className="flex items-center gap-2">
                    <Input
                        id={adding}
                        placeholder={`Add a ${name}`}
                        autoComplete="off"
                        enterKeyHint="done"
                        value={typed}
                        aria-invalid={errors[adding] ? true : undefined}
                        aria-describedby={errors[adding] ? `${adding}-error` : undefined}
                        onChange={(e) => (e.target.value.includes(',') ? add(e.target.value) : setTyped(e.target.value))}
                        onKeyDown={(e) => {
                            if (e.key === 'Enter') {
                                e.preventDefault();
                                add(typed);
                            }
                        }}
                        className="min-w-0 flex-1"
                    />
                    <Button type="button" variant="outline" className="min-h-11" disabled={!typed.trim()} onClick={() => add(typed)}>
                        Add
                    </Button>
                </div>
                <FieldError id={`${adding}-error`} className="font-semibold">
                    {errors[adding]}
                </FieldError>
            </div>
            {asksPresent && of.values.length > 0 && (
                <Field id={`present-${of.key}`} label="Until now it was" hint="This one keeps the price, the stock and the past sales." error={errors[`present-${of.key}`]}>
                    <Choice
                        id={`present-${of.key}`}
                        value={String(of.present ?? '')}
                        placeholder={`Choose a ${name}`}
                        onValueChange={(v) => onChange({ present: Number(v) })}
                        options={of.values.map((v) => ({ value: v.key, label: v.name }))}
                        aria-invalid={errors[`present-${of.key}`] ? true : undefined}
                        aria-describedby={errors[`present-${of.key}`] ? `present-${of.key}-error` : `present-${of.key}-hint`}
                    />
                </Field>
            )}
        </section>
    );
}

const COLUMNS = { product: 'min-[768px]:grid-cols-[minmax(0,1fr)_6.5rem_5rem_5rem_3.75rem]', service: 'grid-cols-[minmax(0,1fr)_6.5rem_3.75rem]' };

/** Every combination of the values, each on or off with its own price, and the stock of a product. */
function VariantTable({ isProduct, options, cellOf, onCell, errors }: { isProduct: boolean; options: DraftOption[]; cellOf: (c: Combination) => Cell; onCell: (changes: Record<string, Partial<Cell>>) => void; errors: Errors }) {
    const n = howMany(options);
    const rows = n <= 100 ? combined(options) : [];
    const off = rows.filter((c) => !cellOf(c).on).length;

    return (
        <section aria-label="All variants" className="flex flex-col gap-4">
            <div>
                <h3 className="text-lg leading-tight font-bold">{n === 1 ? '1 variant' : `${n} variants`}</h3>
                {off > 0 && <p className="text-sm text-muted-foreground">{off} off</p>}
                <FieldError className="mt-1 font-semibold">{errors.variants}</FieldError>
            </div>
            {rows.length > 1 && <SetPrices options={options} onSet={(price, of) => onCell(Object.fromEntries(rows.filter((c) => cellOf(c).on && (of === undefined || c.values.some((v) => v.key === of))).map((c) => [c.id, { price }])))} />}
            {rows.length > 0 && (
                <div>
                    <div aria-hidden="true" className={cn('grid gap-x-3 border-b pb-2 text-sm font-semibold text-muted-foreground', isProduct ? COLUMNS.product : COLUMNS.service, isProduct && 'max-[767px]:hidden')}>
                        <span>Variant</span>
                        <span>Price</span>
                        {isProduct && (
                            <>
                                <span>On shelf</span>
                                <span>Low at</span>
                            </>
                        )}
                        <span className="text-right">On sale</span>
                    </div>
                    <ul>
                        {rows.map((c) => (
                            <VariantRow key={c.id} of={c} isProduct={isProduct} cell={cellOf(c)} onChange={(to) => onCell({ [c.id]: to })} error={errors[`price-${c.id}`]} />
                        ))}
                    </ul>
                </div>
            )}
        </section>
    );
}

/** A row of the table; for a product in a narrow window, a block with a name above each field. */
function VariantRow({ of, isProduct, cell, onChange, error }: { of: Combination; isProduct: boolean; cell: Cell; onChange: (to: Partial<Cell>) => void; error?: string }) {
    const name = of.values.map((v) => v.name).join(', ');
    const label = cn('text-sm text-muted-foreground', isProduct ? 'min-[768px]:sr-only' : 'sr-only');
    const field = (what: 'price' | 'units' | 'low', words: string, more?: { invalid?: boolean }) => (
        <div className="flex min-w-0 flex-col gap-1">
            <FieldLabel htmlFor={`${what}-${of.id}`} className={label}>
                {words}
                <span className="sr-only"> of {name}</span>
            </FieldLabel>
            <Input id={`${what}-${of.id}`} inputMode={what === 'price' ? 'decimal' : 'numeric'} autoComplete="off" value={cell[what]} aria-invalid={more?.invalid || undefined} aria-describedby={more?.invalid ? `price-${of.id}-error` : undefined} onChange={(e) => onChange({ [what]: e.target.value })} className="px-3 tabular-nums" />
        </div>
    );

    return (
        <li className={cn('grid items-center gap-x-3 gap-y-2 border-b py-2.5 last:border-b-0', isProduct ? `grid-cols-3 max-[767px]:py-3.5 ${COLUMNS.product}` : COLUMNS.service)}>
            <div className={cn('min-w-0', isProduct && 'max-[767px]:col-span-2')}>
                <p className={cn('font-semibold wrap-anywhere', !cell.on && 'text-muted-foreground')}>{name}</p>
                {cell.before && of.values.length > 0 && !of.values.every((v) => v.kept) && <p className="text-sm text-muted-foreground">Until now</p>}
            </div>
            {cell.on ? (
                <>
                    {field('price', 'Price', { invalid: !!error })}
                    {isProduct &&
                        (cell.onHand === undefined ? (
                            field('units', 'On shelf')
                        ) : (
                            <div className="flex min-w-0 flex-col gap-1">
                                <span className={label}>On shelf</span>
                                <span className="flex min-h-12.5 items-center font-semibold tabular-nums">{cell.onHand}</span>
                            </div>
                        ))}
                    {isProduct && field('low', 'Low at')}
                </>
            ) : (
                <p className={cn('flex min-h-12.5 items-center text-sm text-muted-foreground', isProduct ? 'max-[767px]:hidden min-[768px]:col-span-3' : '')}>Not sold</p>
            )}
            <Switch checked={cell.on} aria-label={`${name} on sale`} onCheckedChange={(on) => onChange({ on })} className={cn('relative justify-self-end after:absolute after:-inset-2.5', isProduct && 'max-[767px]:col-start-3 max-[767px]:row-start-1')} />
            <FieldError id={`price-${of.id}-error`} className="col-span-full font-semibold">
                {error}
            </FieldError>
        </li>
    );
}

/** One price for all variants, or for all with one value (AS1-4). */
function SetPrices({ options, onSet }: { options: DraftOption[]; onSet: (price: string, of?: number) => void }) {
    const [of, setOf] = useState('all');
    const [price, setPrice] = useState('');
    const several = options.length > 1;
    const set = () => {
        onSet(((minor(price) ?? 0) / 100).toFixed(2), of === 'all' ? undefined : Number(of));
        setPrice('');
    };

    return (
        <div className="flex items-end gap-2">
            {several && (
                <Field id="set-for" label="Set price for" className="min-w-0 flex-1">
                    <Choice id="set-for" value={of} onValueChange={setOf} options={[{ value: 'all', label: 'All variants' }, ...options.flatMap((o) => o.values).map((v) => ({ value: v.key, label: `All ${v.name}` }))]} />
                </Field>
            )}
            <Field
                id="set-price"
                label={several ? 'Price' : 'Set price for all'}
                inputMode="decimal"
                autoComplete="off"
                value={price}
                onChange={(e) => setPrice(e.target.value)}
                onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                        e.preventDefault();

                        if (minor(price) !== null) {
                            set();
                        }
                    }
                }}
                className={several ? 'w-26' : 'w-44'}
            />
            <Button type="button" variant="outline" className="mb-0.5 min-h-11" disabled={minor(price) === null} onClick={set}>
                Set
            </Button>
        </div>
    );
}
