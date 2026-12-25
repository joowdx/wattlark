import { CheckIcon, ChevronDownIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import { ground } from '@/components/Picture';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { FieldDescription, FieldError, FieldLabel, FieldLegend, FieldSet, Field as FieldRow } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { cn } from '@/lib/utils';
import colours from '../../../../resources/pictures/colours.json';
import { COLOURS, ITEMS, KIND_NAMES, ThingPicture, fixed, pesos, separately, thing } from './data';
import type { Part, Thing } from './data';

const text = (minor: number) => (minor / 100).toFixed(2);
const minorOf = (typed: string) => Math.round((Number.parseFloat(typed) || 0) * 100);

export default function PackageForm({ of, onSave, onClose }: { of?: Thing; onSave: (t: Thing) => void; onClose: () => void }) {
    const [kind, setKind] = useState('package');
    const [name, setName] = useState(of?.name ?? '');
    const [colour, setColour] = useState(of?.colour ?? 7);
    const [parts, setParts] = useState<(Part & { key: number })[]>(() => (of?.parts ?? []).map((p, key) => ({ ...p, key })));
    const [typed, setTyped] = useState<string | null>(of && of.price !== separately(of.parts!) ? text(of.price) : null);
    const [tried, setTried] = useState(false);
    const next = useRef(100);
    const focus = useRef<string | null>(null);
    const sum = separately(parts);
    const price = typed ?? (sum > 0 ? text(sum) : '');
    const units = parts.reduce((n, p) => n + (p.usual ? p.quantity : 0), 0);
    const differs = typed !== null && sum > 0 && minorOf(typed) !== sum;
    const more = sum - minorOf(price);

    useEffect(() => {
        if (focus.current) {
            document.getElementById(focus.current)?.focus();
            focus.current = null;
        }
    });

    const set = (key: number, change: Partial<Part>) => setParts(parts.map((p) => (p.key === key ? { ...p, ...change } : p)));
    const add = (part: Part) => {
        const key = next.current++;
        focus.current = part.name === null ? `part-${key}-item` : `part-${key}-name`;
        setParts([...parts, { ...part, key }]);
    };
    const remove = (i: number) => {
        focus.current = parts[i + 1] ? `part-${parts[i + 1].key}-remove` : 'add-item';
        setParts(parts.filter((_, at) => at !== i));
    };
    const taken = parts.filter((p) => p.name === null).map((p) => p.usual);
    const free = ITEMS.filter((t) => !taken.includes(t.id));
    const suggested = free.find((t) => !taken.some((id) => thing(id).kind === t.kind)) ?? free[0];
    const incomplete = parts.some((p) => p.name !== null && (!p.name.trim() || p.items.length < 2));
    const save = () => {
        setTried(true);

        if (units >= 2 && name.trim() && !incomplete && price) {
            onSave({ id: of?.id ?? `p${Date.now()}`, name, kind: 'package', price: minorOf(price), colour, parts });
        }
    };

    return (
        <FormOverlay title={of ? `Edit ${of.name}` : 'Add item'} onClose={onClose}>
            <OverlayBody>
                {!of && (
                    <Field id="kind" label="Sold for">
                        <Choice id="kind" value={kind} onValueChange={setKind} options={Object.entries(KIND_NAMES).map(([value, label]) => ({ value, label }))} />
                    </Field>
                )}
                <div className="flex items-start gap-5 phone:gap-3">
                    <div className="w-[10.65rem] shrink-0 phone:w-28">
                        <ThingPicture of={{ kind: 'package', colour }} />
                    </div>
                    <div className="flex min-w-0 flex-1 flex-col gap-5">
                        <Field id="name" label="Name" placeholder="Like Standard" autoComplete="off" value={name} onChange={(e) => setName(e.target.value)} error={tried && !name.trim() ? 'Give the package a name.' : undefined} />
                        <Field id="price" label="Price" placeholder="Like 130" inputMode="decimal" autoComplete="off" value={price} onChange={(e) => setTyped(e.target.value)} hint={sum > 0 && !differs ? 'The items cost this separately.' : undefined} />
                    </div>
                </div>
                {differs && (
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <p className="min-w-60 flex-1 text-sm text-muted-foreground">
                            The items cost {pesos(sum)} separately, {pesos(Math.abs(more))} {more > 0 ? 'more' : 'less'} than the package.
                        </p>
                        <Button type="button" variant="outline" onClick={() => setTyped(null)}>
                            Use {pesos(sum)}
                        </Button>
                    </div>
                )}
                <FieldSet className="min-w-0 gap-3">
                    <FieldLegend variant="label" className="mb-0">
                        What is in it
                    </FieldLegend>
                    {parts.length === 0 && <FieldDescription>Nothing yet. Add at least two things.</FieldDescription>}
                    <ul className="flex flex-col gap-2.5 empty:hidden">
                        {parts.map((p, i) => (
                            <PartFields
                                key={p.key}
                                id={`part-${p.key}`}
                                part={p}
                                items={ITEMS.filter((t) => t.id === p.usual || !taken.includes(t.id))}
                                tried={tried}
                                onChange={(change) => set(p.key, change)}
                                onRemove={() => remove(i)}
                            />
                        ))}
                    </ul>
                    <div className="flex flex-wrap gap-2">
                        <Button id="add-item" type="button" variant="outline" disabled={free.length === 0} onClick={() => add(fixed(suggested.id))}>
                            <PlusIcon data-icon="inline-start" />
                            Add an item
                        </Button>
                        <Button type="button" variant="outline" onClick={() => add({ name: '', quantity: 1, items: [], usual: '' })}>
                            <PlusIcon data-icon="inline-start" />
                            Add a choice
                        </Button>
                    </div>
                    <FieldDescription>A choice lets the attendant pick, like which detergent. The price stays the same.</FieldDescription>
                    {tried && units < 2 && <FieldError className="font-semibold">A package needs at least two things in it.</FieldError>}
                </FieldSet>
                <FieldRow className="w-auto gap-1.5">
                    <div className="flex items-baseline gap-2">
                        <FieldLabel id="colour-label">Color</FieldLabel>
                        <span className="text-sm text-muted-foreground">{COLOURS[colour]}</span>
                    </div>
                    <ToggleGroup type="single" spacing={3} aria-labelledby="colour-label" value={String(colour)} onValueChange={(c) => c && setColour(Number(c))} className="w-full flex-wrap p-1">
                        {colours.map((c, i) => (
                            <ToggleGroupItem key={i} value={String(i)} aria-label={COLOURS[i]} style={ground(c)} className="size-11 rounded-full p-0 text-white hover:text-white data-[state=on]:text-white data-[state=on]:outline-3 data-[state=on]:outline-offset-3 data-[state=on]:outline-foreground data-[state=on]:outline-solid">
                                {i === colour && <CheckIcon />}
                            </ToggleGroupItem>
                        ))}
                    </ToggleGroup>
                </FieldRow>
            </OverlayBody>
            <OverlayFooter>
                <Button type="button" onClick={save}>
                    {of ? 'Save' : 'Add the item'}
                </Button>
                <Button type="button" variant="outline" onClick={onClose}>
                    Cancel
                </Button>
            </OverlayFooter>
        </FormOverlay>
    );
}

function PartFields({ id, part, items, tried, onChange, onRemove }: { id: string; part: Part; items: Thing[]; tried: boolean; onChange: (change: Partial<Part>) => void; onRemove: () => void }) {
    const choice = part.name !== null;
    const says = choice ? part.name || 'this choice' : thing(part.usual).name;
    const quantity = (
        <Input
            aria-label={`How many of ${says}`}
            inputMode="numeric"
            className="w-14 shrink-0 text-center tabular-nums"
            value={part.quantity || ''}
            onChange={(e) => onChange({ quantity: Number.parseInt(e.target.value, 10) || 0 })}
        />
    );
    const bin = (
        <Button id={`${id}-remove`} type="button" variant="ghost" size="icon" aria-label={`Remove ${says}`} onClick={onRemove}>
            <Trash2Icon />
        </Button>
    );

    if (!choice) {
        return (
            <li className="flex items-center gap-2">
                <ThingPicture of={thing(part.usual)} size={44} />
                <div className="min-w-0 flex-1">
                    <Choice id={`${id}-item`} className="w-full" value={part.usual} onValueChange={(v) => onChange(fixed(v, part.quantity))} options={items.map((t) => ({ value: t.id, label: `${t.name} · ${pesos(t.price)}` }))} />
                </div>
                {quantity}
                {bin}
            </li>
        );
    }

    const products = ITEMS.filter((t) => t.kind === 'product');
    const tick = (product: string, on: boolean) => {
        const picked = products.map((p) => p.id).filter((p) => (p === product ? on : part.items.includes(p)));
        onChange({ items: picked, usual: picked.includes(part.usual) ? part.usual : (picked[0] ?? '') });
    };

    return (
        <li className="my-1 flex flex-col gap-3 rounded-lg border p-3">
            <div className="flex items-end gap-2">
                <Field id={`${id}-name`} label="Name of the choice" placeholder="Like Detergent" autoComplete="off" className="min-w-0 flex-1" value={part.name!} onChange={(e) => onChange({ name: e.target.value })} aria-invalid={(tried && !part.name) || undefined} />
                {quantity}
                {bin}
            </div>
            <div className="grid grid-cols-2 gap-2 phone:grid-cols-1">
                <Field id={`${id}-products`} label="Products to pick from" error={tried && part.items.length < 2 ? 'Tick at least two.' : undefined}>
                    <Popover>
                        <PopoverTrigger asChild>
                            <Button id={`${id}-products`} type="button" variant="outline" className="w-full justify-between rounded-md px-3 font-normal">
                                <span className="truncate">{part.items.map((i) => thing(i).name).join(', ') || 'Tick two or more'}</span>
                                <ChevronDownIcon data-icon="inline-end" />
                            </Button>
                        </PopoverTrigger>
                        <PopoverContent align="start" className="w-(--radix-popover-trigger-width) p-1.5">
                            {products.map((p) => (
                                <FieldRow key={p.id} orientation="horizontal" className="min-h-11 gap-3 rounded-sm px-2 hover:bg-accent">
                                    <Checkbox id={`${id}-${p.id}`} checked={part.items.includes(p.id)} onCheckedChange={(on) => tick(p.id, on === true)} />
                                    <FieldLabel htmlFor={`${id}-${p.id}`} className={cn('flex-1 font-normal')}>
                                        <ThingPicture of={p} size={28} />
                                        {p.name}
                                        <span className="ml-auto text-muted-foreground">{pesos(p.price)}</span>
                                    </FieldLabel>
                                </FieldRow>
                            ))}
                        </PopoverContent>
                    </Popover>
                </Field>
                <Field id={`${id}-usual`} label="The usual one">
                    <Choice key={part.items.join()} id={`${id}-usual`} className="w-full" disabled={part.items.length === 0} value={part.usual} onValueChange={(usual) => onChange({ usual })} options={part.items.map((i) => ({ value: i, label: thing(i).name }))} />
                </Field>
            </div>
        </li>
    );
}
