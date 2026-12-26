import { Check, Minus, Plus } from 'lucide-react';
import type { ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Sheet, SheetContent, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { Toggle } from '@/components/ui/toggle';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { useWide } from '@/hooks/useWide';
import { cn } from '@/lib/utils';
import { ThingPicture, costOf, notWith, pesos, priceRange, thing } from './data';
import type { Thing } from './data';

export type Extras = Record<string, number>;
const RING = 'ring-3 ring-primary ring-offset-3 ring-offset-muted';
/** What an order has from before: picked, but not of now. */
const HAD = 'ring-3 ring-[#b3b3b3] ring-offset-3 ring-offset-muted';
const NONE = 'None on hand';

/** What everything is picked in: a dialog, or a sheet from the bottom of a narrow window. */
export function Picking({ of, title, about, foot, onClose, children }: { of: Thing; title: string; about: string; foot?: ReactNode; onClose: () => void; children: ReactNode }) {
    const wide = useWide();
    const onOpenChange = (open: boolean) => !open && onClose();
    const head = (heading: ReactNode) => (
        <div className="flex items-center gap-3.5">
            <ThingPicture of={of} size={56} />
            <div className="min-w-0">
                {heading}
                <p className="text-sm text-muted-foreground">{about}</p>
            </div>
        </div>
    );
    const body = (
        <>
            <div className="flex min-h-0 flex-col gap-5 overflow-auto px-6 pt-1.5 pb-6 phone:px-4">{children}</div>
            {foot && <div className="flex items-center justify-between gap-4 border-t px-6 py-4 phone:px-4">{foot}</div>}
        </>
    );

    return wide ? (
        <Dialog open onOpenChange={onOpenChange}>
            <DialogContent aria-describedby={undefined} className="flex max-h-[90vh] flex-col gap-0 p-0 sm:max-w-2xl">
                <DialogHeader className="p-6 pr-16 pb-4">{head(<DialogTitle className="text-xl leading-tight font-bold">{title}</DialogTitle>)}</DialogHeader>
                {body}
            </DialogContent>
        </Dialog>
    ) : (
        <Sheet open onOpenChange={onOpenChange}>
            <SheetContent side="bottom" aria-describedby={undefined} className="max-h-[92vh] gap-0 rounded-t-2xl">
                <SheetHeader className="p-4 pr-16">{head(<SheetTitle className="text-xl leading-tight font-bold">{title}</SheetTitle>)}</SheetHeader>
                {body}
            </SheetContent>
        </Sheet>
    );
}

const TILES = 'grid w-full grid-cols-[repeat(auto-fill,6.75rem)] items-start gap-x-4 gap-y-5 max-[420px]:grid-cols-3';
const TILE = 'group h-auto w-full min-w-0 flex-col items-stretch justify-start gap-0 rounded-md p-0 text-left font-normal whitespace-normal hover:bg-transparent hover:text-foreground data-[state=on]:bg-transparent disabled:opacity-100';

/** The inside of one tile with a picture. */
function Face({ of, on, had = false, mark, about, off }: { of: Thing; on: boolean; had?: boolean; mark?: ReactNode; about?: ReactNode; off?: string }) {
    return (
        <>
            <span className={cn('relative block rounded-md', on ? RING : had && HAD)}>
                <ThingPicture of={of} className={cn('w-full', off && 'opacity-40')} />
                {mark && <span className={cn('absolute top-2 right-2 grid h-7.5 min-w-7.5 place-items-center rounded-full px-1.5 text-sm font-bold shadow-lg', on ? 'bg-primary text-primary-foreground' : had ? 'bg-[#e2e2e2] text-background' : 'bg-background text-primary')}>{mark}</span>}
            </span>
            <span className={cn('mt-2.5 block font-bold wrap-anywhere', off && 'text-muted-foreground')}>{of.name}</span>
            {off ? <span className="block text-sm font-semibold text-warning">{off}</span> : about}
        </>
    );
}

const small = (text: ReactNode) => <span className="block text-sm text-muted-foreground">{text}</span>;
const TICK = <Check className="size-4.5 stroke-3" aria-hidden="true" />;

/** One of a choice of a package. */
export function ChoicePicking({ of, name, items, picked, onPick, onClose }: { of: Thing; name: string; items: string[]; picked: string; onPick: (id: string) => void; onClose: () => void }) {
    return (
        <Picking of={of} title={name} about={`In ${of.name}, at the same price`} onClose={onClose}>
            <ToggleGroup type="single" spacing={4} aria-label={name} value={picked} onValueChange={(id) => (id ? onPick(id) : onClose())} className={TILES}>
                {items.map(thing).map((t) => (
                    <ToggleGroupItem key={t.id} value={t.id} disabled={!t.onHand} className={TILE}>
                        <Face of={t} on={t.id === picked} mark={t.id === picked && TICK} about={small(`${t.onHand} on hand`)} off={t.onHand ? undefined : NONE} />
                    </ToggleGroupItem>
                ))}
            </ToggleGroup>
        </Picking>
    );
}

/** One value of each option. */
export function VariantPicking({ of, picked, onPick, onClose, foot }: { of: Thing; picked: string[]; onPick: (option: number, value: string) => void; onClose: () => void; foot?: ReactNode }) {
    const options = of.options ?? [];
    const matching = (values: (string | undefined)[]) => Object.entries(of.variants ?? {}).filter(([key]) => values.every((v, i) => !v || key.split(',')[i] === v)).map(([, v]) => v);

    return (
        <Picking of={of} title={of.name} about={options.length > 1 ? priceRange(of) : options[0][0]} onClose={onClose} foot={foot}>
            {options.map(([name, values], at) => (
                <section key={name} aria-label={name}>
                    {options.length > 1 && <h3 className="mb-2.5 font-semibold">{name}</h3>}
                    <ToggleGroup type="single" spacing={3} aria-label={name} value={picked[at] ?? ''} onValueChange={(v) => v && onPick(at, v)} className={cn('grid w-full', values.length % 3 === 0 ? 'grid-cols-3' : 'grid-cols-2')}>
                        {values.map((value) => {
                            const wanted = options.map((_, i) => (i === at ? value : picked[i]));
                            const found = matching(wanted);
                            const sure = wanted.every(Boolean);
                            const none = sure && found[0]?.onHand === 0;

                            return (
                                <ToggleGroupItem key={value} value={value} disabled={!found.length || none} className="h-auto min-h-20 w-full flex-col items-start justify-center gap-0.5 rounded-lg bg-white/10 px-4 py-3 text-left whitespace-normal hover:bg-white/15 hover:text-foreground data-[state=on]:bg-white/10 data-[state=on]:ring-3 data-[state=on]:ring-primary data-[state=on]:ring-inset phone:px-3">
                                    <span className="text-lg leading-tight font-bold">{value}</span>
                                    <span className={sure ? 'font-semibold' : 'text-muted-foreground'}>
                                        {!sure && found.length > 1 && 'from '}
                                        {pesos(Math.min(...found.map((v) => v.price)))}
                                    </span>
                                    {sure && found[0].onHand !== undefined && <span className={none ? 'font-semibold text-warning' : 'text-muted-foreground'}>{none ? NONE : `${found[0].onHand} on hand`}</span>}
                                </ToggleGroupItem>
                            );
                        })}
                    </ToggleGroup>
                </section>
            ))}
        </Picking>
    );
}

/**
 * None, one or several add-ons, for one single item or for all of them. For an order, `had` is what each has from before:
 * that stays, and `ones` is only what is new.
 */
export function AddOnPicking({ of, values, ones, had, at, onAt, onChange, onClose, onDone = onClose }: { of: Thing; values: string[]; ones: Extras[]; had?: Extras[]; at: number | 'all'; onAt: (at: number | 'all') => void; onChange: (ones: Extras[]) => void; onClose: () => void; onDone?: () => void }) {
    const offered = (t: Thing) => !notWith(of, t.id, values);
    const all = at === 'all';
    const places = all ? [...ones.keys()] : [at];
    const total = ones.reduce((sum, o) => sum + costOf(o), 0);
    const things = (of.addOns ?? []).map((o) => thing(o.id)).sort((a, b) => Number(offered(b)) - Number(offered(a)));
    const label = had ? 'New add-ons' : ones.length > 1 ? `Add-ons for all ${ones.length}` : 'Add-ons';

    return (
        <Picking
            of={of}
            title="Add-ons"
            about={[of.name, ...values].join(', ')}
            onClose={onClose}
            foot={
                <>
                    <p>
                        <span className="block text-sm text-muted-foreground">{label}</span>
                        <strong className="text-xl font-bold tabular-nums">{pesos(total)}</strong>
                    </p>
                    <Button type="button" className="min-w-32" disabled={!!had && total === 0} onClick={onDone}>
                        {had ? 'Go on' : 'Done'}
                    </Button>
                </>
            }
        >
            {ones.length > 1 && (
                <ToggleGroup type="single" spacing={2} aria-label="For which one" value={String(at)} onValueChange={(v) => v && onAt(v === 'all' ? v : Number(v))} className="flex-wrap">
                    {['all', ...ones.keys()].map((v) => (
                        <ToggleGroupItem key={v} value={String(v)} aria-label={v === 'all' ? undefined : `${of.name} ${Number(v) + 1}`} className="h-11 min-w-11 rounded-full bg-white/10 px-4 font-bold data-[state=on]:bg-primary data-[state=on]:text-primary-foreground">
                            {v === 'all' ? `All ${ones.length}` : Number(v) + 1}
                        </ToggleGroupItem>
                    ))}
                </ToggleGroup>
            )}
            <div role="group" aria-label="Add-ons" className={TILES}>
                {things.map((t) => {
                    const hadAt = (i: number) => (had?.[i][t.id] ?? 0) > 0;
                    /** Where it can still be taken: one that is One only is not taken twice. */
                    const free = places.filter((i) => !(t.oneOnly && hadAt(i)));
                    const isNew = free.filter((i) => ones[i][t.id] > 0);
                    const set = (n: number) => onChange(ones.map((o, i) => (free.includes(i) ? { ...o, [t.id]: n && all ? o[t.id] || n : n } : o)));
                    const n = all ? places.length - free.length + isNew.length : (ones[at][t.id] ?? 0);
                    const on = free.length > 0 && isNew.length === free.length;
                    const before = places.every(hadAt);
                    const counts = on && !all && !t.oneOnly;
                    const off = offered(t) ? undefined : `Not with ${notWith(of, t.id, values)}`;

                    return (
                        <div key={t.id} className="relative">
                            <Toggle pressed={on || before} disabled={!!off || !free.length} className={TILE} onPressedChange={() => (counts ? undefined : set(on ? 0 : 1))}>
                                <Face
                                    of={t}
                                    on={on}
                                    had={before}
                                    off={off}
                                    mark={on ? (counts ? n : TICK) : before ? TICK : all && n > 0 && `${n} of ${ones.length}`}
                                    about={
                                        <>
                                            {small(pesos(t.price))}
                                            {before ? small('Has it already') : t.onHand !== undefined && small(`${t.onHand} on hand`)}
                                        </>
                                    }
                                />
                            </Toggle>
                            {counts && (
                                <div className="absolute inset-x-0 top-0 aspect-square">
                                    <div className="absolute inset-x-0 bottom-0 flex items-center justify-between rounded-b-md bg-background/85">
                                        <Button type="button" variant="ghost" size="icon" className="rounded-full" aria-label={`One less ${t.name}`} onClick={() => set(n - 1)}>
                                            <Minus />
                                        </Button>
                                        <Button type="button" variant="ghost" size="icon" className="rounded-full" aria-label={`One more ${t.name}`} onClick={() => set(n + 1)}>
                                            <Plus />
                                        </Button>
                                    </div>
                                </div>
                            )}
                        </div>
                    );
                })}
            </div>
        </Picking>
    );
}
