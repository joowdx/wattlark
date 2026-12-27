import { ChevronDownIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import AsksFields from '@/components/AsksFields';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import { Button } from '@/components/ui/button';
import { DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { FieldDescription, FieldError, FieldLegend, FieldSet } from '@/components/ui/field';
import { useKept, useOverlay } from '@/hooks/useOverlay';
import { startingAsks } from '@/lib/asks';
import { cn } from '@/lib/utils';
import type { ItemKind } from '@/types';
import { ThingPicture, pesos } from './data';
import type { Offer, Thing } from './data';
import VariantFields from './VariantFields';
import { beforeOf, check, minor, newOption, saved, starting } from './variants';
import type { Cell, Combination, DraftOption, Errors } from './variants';

/** What a drawing starts with, over the item as it is. */
export type Preset = { name?: string; options?: [string, string[]][]; prices?: string[]; checked?: boolean };
const listed = new Intl.ListFormat('en', { type: 'conjunction' });

/** The form of an item of the price list, with its variants. */
export default function ItemForm({ item, things, preset, onSave }: { item?: Thing; things: Thing[]; preset?: Preset; onSave: (thing: Thing) => void }) {
    const { close, leave } = useOverlay();
    const form = useRef<HTMLFormElement>(null);
    const [kind, setKind] = useState<ItemKind>(item?.kind ?? 'product');
    const [name, setName] = useState(item?.name ?? preset?.name ?? '');
    const [price, setPrice] = useState(item ? (item.price / 100).toFixed(2) : '');
    const [unit, setUnit] = useState(item?.unit ?? '');
    const [asked, setAsked] = useState(startingAsks(kind));
    const [offers, setOffers] = useState(item?.addOns ?? []);
    const [start] = useState(() => starting(item));
    const [options, setOptions] = useState<DraftOption[]>(() => preset?.options?.map(([n, v]) => newOption(n, v)) ?? start.options);
    const [on, setOn] = useState(options.length > 0);
    const [typed, setTyped] = useState<Record<string, Partial<Cell>>>(() => (preset?.prices ? Object.fromEntries((options[0]?.values ?? []).map((v, i) => [String(v.key), { price: preset.prices![i] }])) : {}));
    const [tries, setTries] = useState(preset?.checked ? 1 : 0);
    const isProduct = kind === 'product';
    const cellOf = (c: Combination): Cell => {
        const before = beforeOf(c, options);

        return { on: true, price: '', units: '0', low: '', ...(before !== undefined && start.cells[before]), ...typed[c.id] };
    };
    const [errors, setErrors] = useState<Errors>(() => (preset?.checked ? check(options, cellOf, false) : {}));
    const asksPresent = !!item?.sold;
    const picture: Thing = item ?? { id: 'new', name, kind, price: 0, icon: isProduct ? 'detergent' : 'stars', colour: 6 };
    useKept(() => form.current!);

    // The first mistake gets the focus.
    useEffect(() => {
        if (tries) {
            const wrong = form.current?.querySelector<HTMLElement>('[aria-invalid=true]');
            wrong?.focus({ preventScroll: true });
            wrong?.scrollIntoView({ block: 'center' });
        }
    }, [tries]);

    const save = () => {
        const wrong = on ? check(options, cellOf, asksPresent) : ({} as Errors);

        if (!name.trim()) {
            wrong.name = 'Type a name.';
        }

        if (!on && minor(price) === null) {
            wrong.price = 'Type a price.';
        }

        setErrors(wrong);
        setTries(tries + 1);

        if (!Object.keys(wrong).length) {
            const base: Thing = { ...picture, id: item?.id ?? `new-${name}`, name: name.trim(), kind, unit, addOns: offers.length ? offers : undefined, price: minor(price) ?? 0, onHand: isProduct ? (item?.onHand ?? 0) : undefined };
            onSave(on ? { ...base, onHand: undefined, low: undefined, ...saved(options, cellOf) } : base);
            close();
        }
    };

    return (
        <form
            ref={form}
            noValidate
            className="flex min-h-0 flex-col"
            onSubmit={(e) => {
                e.preventDefault();
                save();
            }}
        >
            <OverlayBody>
                {!item && (
                    <Field id="kind" label="Sold for">
                        <Choice
                            id="kind"
                            value={kind}
                            onValueChange={(k) => setKind(k as ItemKind)}
                            options={[
                                { value: 'product', label: 'Product' },
                                { value: 'service', label: 'Service' },
                            ]}
                        />
                    </Field>
                )}
                <div className="flex items-start gap-5 phone:gap-3">
                    <div className={cn('shrink-0', on ? 'w-19' : 'w-[10.65rem] phone:w-28')}>
                        <ThingPicture of={picture} />
                    </div>
                    <div className="flex min-w-0 flex-1 flex-col gap-5">
                        <Field id="name" label="Name" placeholder="Like Linen Spray" autoComplete="off" value={name} onChange={(e) => setName(e.target.value)} error={errors.name} />
                        {!on && <Field id="price" label="Price" placeholder="Like 12.50" inputMode="decimal" autoComplete="off" value={price} onChange={(e) => setPrice(e.target.value)} error={errors.price} />}
                    </div>
                </div>
                <VariantFields
                    isProduct={isProduct}
                    on={on}
                    locked={!!item?.options && !!item.sold}
                    onSwitch={(next) => {
                        setOn(next);
                        setErrors({});

                        if (next && !options.length) {
                            setOptions([newOption()]);
                        }
                    }}
                    options={options}
                    onOptions={setOptions}
                    asksPresent={asksPresent}
                    cellOf={cellOf}
                    onCell={(changes) => setTyped((now) => ({ ...now, ...Object.fromEntries(Object.entries(changes).map(([id, to]) => [id, { ...now[id], ...to }])) }))}
                    errors={errors}
                />
                {isProduct && (
                    <div className="grid grid-cols-2 items-start gap-5 phone:gap-3.5">
                        <Field id="unit" label="Sold by the" hint="Like sachet or bottle." autoComplete="off" value={unit} onChange={(e) => setUnit(e.target.value)} />
                        {!on && <Field id="low" label="Low at" hint="Empty for no warning." inputMode="numeric" autoComplete="off" defaultValue={item?.low ?? ''} />}
                    </div>
                )}
                {kind === 'service' && <AddOnFields item={item} options={on ? options : []} things={things} offers={offers} onChange={setOffers} />}
                <AsksFields id="item" kind={kind} asked={asked} wasTracked={false} onChange={setAsked} errors={{}} />
                <input type="hidden" name="held" value={JSON.stringify([kind, name, price, unit, on, options, typed, offers])} />
            </OverlayBody>
            <OverlayFooter>
                <Button type="submit">{item ? 'Save' : 'Add the item'}</Button>
                <Button type="button" variant="outline" onClick={() => leave()}>
                    Cancel
                </Button>
            </OverlayFooter>
        </form>
    );
}

/** The add-ons as in 024, each with the values that it is not offered for. */
function AddOnFields({ item, options, things, offers, onChange }: { item?: Thing; options: DraftOption[]; things: Thing[]; offers: Offer[]; onChange: (offers: Offer[]) => void }) {
    const free = things.filter((t) => t.addOnOnly && t !== item && !offers.some((o) => o.id === t.id));

    return (
        <FieldSet className="min-w-0 gap-3">
            <FieldLegend variant="label" className="mb-0">
                Add-ons
            </FieldLegend>
            <FieldDescription>Extras a customer can take with it, each at its own price.</FieldDescription>
            <ul className="flex flex-col gap-3 empty:hidden">
                {offers.map((o) => {
                    const t = things.find((x) => x.id === o.id)!;
                    const says = o.notFor.length ? `Not for ${listed.format(o.notFor)}` : 'For all';
                    const none = options.some((x) => x.values.length > 0 && x.values.every((v) => o.notFor.includes(v.name)));

                    return (
                        <li key={o.id} className="flex flex-wrap items-center gap-x-3 gap-y-2">
                            <ThingPicture of={t} size={44} />
                            <div className="min-w-0 flex-1">
                                <p className="font-semibold wrap-anywhere">{t.name}</p>
                                <p className="text-sm text-muted-foreground">{pesos(t.price)}</p>
                            </div>
                            {options.length > 0 && (
                                <DropdownMenu>
                                    <DropdownMenuTrigger asChild>
                                        <Button type="button" variant="outline" aria-label={`${t.name}: ${says}, change`} aria-invalid={none || undefined} className="min-h-11 w-48 justify-between rounded-md px-3.5 font-normal aria-invalid:border-destructive phone:order-last phone:ml-14 phone:w-[calc(100%-3.5rem)]">
                                            <span className={o.notFor.length ? 'truncate font-semibold text-warning' : 'truncate'}>{says}</span>
                                            <ChevronDownIcon data-icon="inline-end" />
                                        </Button>
                                    </DropdownMenuTrigger>
                                    <DropdownMenuContent align="end" className="w-64">
                                        {options.map((x) => (
                                            <div key={x.key} role="group" aria-label={x.name}>
                                                <DropdownMenuLabel className="text-muted-foreground">Not for this {x.name.toLowerCase()}</DropdownMenuLabel>
                                                {x.values.map((v) => (
                                                    <DropdownMenuCheckboxItem key={v.key} className="min-h-11 text-base" checked={o.notFor.includes(v.name)} onSelect={(e) => e.preventDefault()} onCheckedChange={(ticked) => onChange(offers.map((y) => (y === o ? { ...o, notFor: ticked ? [...o.notFor, v.name] : o.notFor.filter((n) => n !== v.name) } : y)))}>
                                                        {v.name}
                                                    </DropdownMenuCheckboxItem>
                                                ))}
                                            </div>
                                        ))}
                                    </DropdownMenuContent>
                                </DropdownMenu>
                            )}
                            <Button type="button" variant="ghost" size="icon" aria-label={`Remove ${t.name}`} onClick={() => onChange(offers.filter((x) => x !== o))}>
                                <Trash2Icon />
                            </Button>
                            <FieldError className="w-full font-semibold">{none && 'No variant would offer it. Remove it instead.'}</FieldError>
                        </li>
                    );
                })}
            </ul>
            {free.length > 0 && (
                <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                        <Button type="button" variant="outline" className="self-start">
                            <PlusIcon data-icon="inline-start" />
                            Add an add-on
                        </Button>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="start" className="w-72">
                        {free.map((t) => (
                            <DropdownMenuItem key={t.id} className="min-h-11 text-base" onSelect={() => onChange([...offers, { id: t.id, notFor: [] }])}>
                                {t.name}
                                <span className="ml-auto text-muted-foreground tabular-nums">{pesos(t.price)}</span>
                            </DropdownMenuItem>
                        ))}
                    </DropdownMenuContent>
                </DropdownMenu>
            )}
        </FieldSet>
    );
}
