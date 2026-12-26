import { ChevronDownIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useRef, useState } from 'react';
import type { ReactNode } from 'react';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field as FieldRow, FieldDescription, FieldError, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from '@/components/ui/item';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Switch } from '@/components/ui/switch';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { useKept, useOverlay } from '@/hooks/useOverlay';
import { ITEMS, ThingPicture, offeredBy, pesos, pickedIn, priceRange, saveThing, thing } from './data';
import type { Offer, Sold, Thing } from './data';

const KINDS: Record<Thing['kind'], string> = { washer: 'Washing', dryer: 'Drying', service: 'Service', product: 'Product', package: 'Package' };
const SOLD: Record<Sold, string> = { alone: 'On its own', add_on: 'Add-on only', choice: 'Choice only' };
const ABOUT: Record<Sold, string> = {
    alone: 'On Sell and the Counter. It can be an add-on or a choice too.',
    add_on: 'Only with an item that offers it as an add-on.',
    choice: 'Only as a pick in a package.',
};
const isEither = (t: Thing) => t.kind === 'product' || t.kind === 'service';
const cannotBeSold = ({ id, sold }: Thing) => (sold === 'add_on' && !offeredBy(id).length) || (sold === 'choice' && !pickedIn(id).length);
/** Why the server refuses it (contracts/owner-web.md). */
const refusal = ({ id }: Thing, sold: Sold) => {
    const picked = pickedIn(id);
    const offered = offeredBy(id);

    if (sold === 'add_on' && picked.length) {
        return `It is a pick in ${listed.format(picked)}. Take it out of ${picked.length > 1 ? 'them' : 'it'} first.`;
    }

    if (sold === 'choice' && offered.length) {
        return `${listed.format(offered)} ${offered.length > 1 ? 'offer' : 'offers'} it as an add-on. Take it off there first.`;
    }
};
const listed = new Intl.ListFormat('en', { type: 'conjunction' });
const notFor = (o: Offer) => (o.notFor.length ? `Not for ${listed.format(o.notFor)}` : undefined);

/** The price list, with the add-ons of each item, and the form where they are set (024 US1). */
export default function Prices() {
    const [editing, setEditing] = useState<Thing>();

    return (
        <>
            <ItemGroup aria-label="Prices">
                {ITEMS.map((t) => (
                    <Item key={t.id} role="listitem" size="sm" className="flex-nowrap items-start gap-3 px-0 py-2">
                        <ItemMedia className="translate-y-0!">
                            <ThingPicture of={t} size={48} />
                        </ItemMedia>
                        <ItemContent className="min-w-0 gap-0.5">
                            <ItemTitle className="wrap-anywhere">{t.name}</ItemTitle>
                            <ItemDescription>
                                {priceRange(t)}, {KINDS[t.kind].toLowerCase()}
                            </ItemDescription>
                            {t.sold && t.sold !== 'alone' && (
                                <p className="mt-1.5 flex flex-wrap gap-1.5">
                                    <Badge variant="outline">{SOLD[t.sold]}</Badge>
                                    {cannotBeSold(t) && (
                                        <Badge variant="outline" className="text-warning">
                                            Cannot be sold yet
                                        </Badge>
                                    )}
                                </p>
                            )}
                            {t.addOns && (
                                <ul aria-label={`Add-ons of ${t.name}`} className="mt-1.5 flex flex-wrap gap-1.5">
                                    {t.addOns.map((o) => (
                                        <li key={o.id}>
                                            <Badge variant="secondary" className="gap-1.5 text-sm font-normal whitespace-normal">
                                                {thing(o.id).name}
                                                {notFor(o) && <strong className="font-semibold text-warning">{notFor(o)}</strong>}
                                            </Badge>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </ItemContent>
                        <ItemActions>
                            <Button type="button" variant="outline" size="sm" aria-label={`Edit ${t.name}`} onClick={() => setEditing(t)}>
                                Edit
                            </Button>
                        </ItemActions>
                    </Item>
                ))}
            </ItemGroup>
            {editing && (
                <FormOverlay title={`Edit ${editing.name}`} onClose={() => setEditing(undefined)}>
                    <EditForm of={editing} />
                </FormOverlay>
            )}
        </>
    );
}

function EditForm({ of }: { of: Thing }) {
    const { close, leave } = useOverlay();
    const form = useRef<HTMLFormElement>(null);
    const [offers, setOffers] = useState(of.addOns ?? []);
    const [sold, setSold] = useState<Sold>(of.sold ?? 'alone');
    const [oneOnly, setOneOnly] = useState(of.oneOnly ?? of.kind === 'service');
    const [refused, setRefused] = useState<string>();
    useKept(() => form.current!);

    return (
        <form
            ref={form}
            className="flex min-h-0 flex-col"
            onSubmit={(e) => {
                e.preventDefault();

                const why = refusal(of, sold);
                setRefused(why);

                if (!why && !offers.some((o) => nothingLeft(of, o))) {
                    saveThing(of.id, { sold, oneOnly, addOns: offers });
                    close();
                }
            }}
        >
            <OverlayBody>
                <div className="flex items-start gap-5 phone:gap-3">
                    <ThingPicture of={of} size={76} />
                    <Field id="name" name="name" label="Name" autoComplete="off" defaultValue={of.name} className="min-w-0 flex-1" />
                </div>
                {isEither(of) && (
                    <SoldFields
                        sold={sold}
                        oneOnly={oneOnly}
                        error={refused}
                        onSold={(next) => {
                            setSold(next);
                            setRefused(undefined);
                        }}
                        onOneOnly={setOneOnly}
                    />
                )}
                {of.kind !== 'product' && <AddOnFields of={of} offers={offers} onChange={setOffers} />}
                <input type="hidden" name="add_ons" value={JSON.stringify(offers)} />
            </OverlayBody>
            <OverlayFooter>
                <Button type="submit">Save</Button>
                <Button type="button" variant="outline" onClick={() => leave()}>
                    Cancel
                </Button>
            </OverlayFooter>
        </form>
    );
}

/** Where it is sold, and whether a single item can have it more than once. */
function SoldFields({ sold, oneOnly, error, onSold, onOneOnly }: { sold: Sold; oneOnly: boolean; error?: string; onSold: (sold: Sold) => void; onOneOnly: (on: boolean) => void }) {
    return (
        <>
            <Field id="sold" label="Sold" hint={ABOUT[sold]} error={error}>
                <input type="hidden" name="sold" value={sold} />
                <ToggleGroup id="sold" type="single" variant="outline" aria-label="Sold" aria-describedby={error ? 'sold-error sold-hint' : 'sold-hint'} value={sold} onValueChange={(next) => next && onSold(next as Sold)}>
                    {Object.entries(SOLD).map(([value, name]) => (
                        <ToggleGroupItem key={value} value={value} className="min-h-11 px-4 data-[state=on]:bg-primary data-[state=on]:text-primary-foreground phone:px-2.5">
                            {name}
                        </ToggleGroupItem>
                    ))}
                </ToggleGroup>
            </Field>
            {sold !== 'choice' && (
                <div>
                    <input type="hidden" name="one_only" value={oneOnly ? '1' : '0'} />
                    <FieldRow orientation="horizontal">
                        <FieldLabel htmlFor="one-only" className="min-h-11 flex-1 items-center">
                            One only
                        </FieldLabel>
                        <Switch id="one-only" checked={oneOnly} onCheckedChange={onOneOnly} aria-describedby="one-only-hint" />
                    </FieldRow>
                    <FieldDescription id="one-only-hint">A single item can have it once.</FieldDescription>
                </div>
            )}
        </>
    );
}

/** The option of which every value is taken away, so that no variant offers the add-on. */
const nothingLeft = (of: Thing, offer: Offer) => of.options?.find(([, values]) => values.every((v) => offer.notFor.includes(v)));

function AddOnFields({ of, offers, onChange }: { of: Thing; offers: Offer[]; onChange: (offers: Offer[]) => void }) {
    const free = ITEMS.filter((t) => t !== of && isEither(t) && t.sold !== 'choice' && !t.options);
    const change = (id: string, notForNow: string[]) => onChange(offers.map((o) => (o.id === id ? { id, notFor: notForNow } : o)));

    return (
        <FieldSet className="min-w-0 gap-3">
            <FieldLegend variant="label" className="mb-0">
                Add-ons
            </FieldLegend>
            <FieldDescription>Extras a customer can take with it, each at its own price.{of.options && ` Leave out a ${of.options[0][0].toLowerCase()} that already includes one.`}</FieldDescription>
            <ul className="flex flex-col gap-3 empty:hidden">
                {offers.map((o) => {
                    const t = thing(o.id);
                    const gone = nothingLeft(of, o);

                    return (
                        <li key={o.id}>
                            <FieldRow data-invalid={gone ? true : undefined} className="w-auto gap-1.5">
                                <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                                    <ThingPicture of={t} size={44} />
                                    <div className="min-w-0 flex-1">
                                        <p className="font-semibold wrap-anywhere">{t.name}</p>
                                        <p className="text-sm text-muted-foreground">{pesos(t.price)}</p>
                                    </div>
                                    {of.options && <OfferedFor of={of} offer={o} invalid={!!gone} onChange={(values) => change(o.id, values)} />}
                                    <Button type="button" variant="ghost" size="icon" aria-label={`Remove ${t.name}`} onClick={() => onChange(offers.filter((other) => other !== o))}>
                                        <Trash2Icon />
                                    </Button>
                                </div>
                                <FieldError id={`${o.id}-error`} className="font-semibold">
                                    {gone && `Tick at least one ${gone[0].toLowerCase()}, or remove ${t.name}.`}
                                </FieldError>
                            </FieldRow>
                        </li>
                    );
                })}
            </ul>
            <Popover modal>
                <PopoverTrigger asChild>
                    <Button type="button" variant="outline" className="self-start">
                        <PlusIcon data-icon="inline-start" />
                        Add an add-on
                    </Button>
                </PopoverTrigger>
                <PopoverContent align="start" aria-label="Items to offer as add-ons" className="max-h-(--radix-popover-content-available-height) w-80 max-w-[calc(100vw-2rem)] overflow-y-auto p-1.5">
                    {free.map((t) => (
                        <Tick key={t.id} id={`offer-${t.id}`} on={offers.some((o) => o.id === t.id)} onTick={(on) => onChange(on ? [...offers, { id: t.id, notFor: [] }] : offers.filter((o) => o.id !== t.id))}>
                            <ThingPicture of={t} size={28} />
                            <span className="min-w-0 wrap-anywhere">{t.name}</span>
                            <span className="ml-auto text-muted-foreground tabular-nums">{pesos(t.price)}</span>
                        </Tick>
                    ))}
                </PopoverContent>
            </Popover>
        </FieldSet>
    );
}

/** The values of the item's variants, ticked where the add-on is offered (AS1-9). */
function OfferedFor({ of, offer, invalid, onChange }: { of: Thing; offer: Offer; invalid: boolean; onChange: (notFor: string[]) => void }) {
    const { name } = thing(offer.id);
    const says = notFor(offer);

    return (
        <Popover modal>
            <PopoverTrigger asChild>
                <Button type="button" variant="outline" aria-label={`${name}: ${says ?? 'For all'}, change`} aria-invalid={invalid || undefined} aria-describedby={invalid ? `${offer.id}-error` : undefined} className="min-h-11 w-52 justify-between rounded-md px-3.5 font-normal aria-invalid:border-destructive phone:order-last phone:ml-14 phone:w-[calc(100%-3.5rem)]">
                    <span className={says ? 'truncate font-semibold text-warning' : 'truncate'}>{says ?? 'For all'}</span>
                    <ChevronDownIcon data-icon="inline-end" />
                </Button>
            </PopoverTrigger>
            <PopoverContent align="end" aria-label={`Offer ${name} for`} className="max-h-(--radix-popover-content-available-height) w-64 overflow-y-auto p-3">
                <p className="mb-2 font-semibold">Offer {name} for</p>
                {of.options!.map(([option, values]) => (
                    <FieldSet key={option} className="gap-0 not-first-of-type:mt-3">
                        <FieldLegend variant="label" className="mb-0 text-muted-foreground">
                            {option}
                        </FieldLegend>
                        {values.map((v) => (
                            <Tick key={v} id={`${offer.id}-${v}`} on={!offer.notFor.includes(v)} onTick={(on) => onChange(of.options!.flatMap(([, all]) => all).filter((o) => (o === v ? !on : offer.notFor.includes(o))))}>
                                {v}
                            </Tick>
                        ))}
                    </FieldSet>
                ))}
            </PopoverContent>
        </Popover>
    );
}

function Tick({ id, on, onTick, children }: { id: string; on: boolean; onTick: (on: boolean) => void; children: ReactNode }) {
    return (
        <FieldRow orientation="horizontal" className="gap-3 rounded-sm px-2 hover:bg-accent">
            <Checkbox id={id} className="size-5" checked={on} onCheckedChange={(checked) => onTick(checked === true)} />
            <FieldLabel htmlFor={id} className="min-h-11 min-w-0 flex-1 items-center font-normal">
                {children}
            </FieldLabel>
        </FieldRow>
    );
}
