import { Camera, ChevronDown, Plus, X } from 'lucide-react';
import { useState } from 'react';
import { QuantityField } from '@/components/SaleLineFields';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { ITEMS, ThingPicture, notWith, pesos, priceRange, thing } from './data';
import type { Thing } from './data';
import { AddOnPicking, ChoicePicking, VariantPicking } from './Picking';
import type { Extras } from './Picking';

type Line = { key: number; of: string; values: string[]; picks: string[]; ones: Extras[] };
type Open = { what: 'variant'; of: string; values: string[]; line?: number } | { what: 'choice'; line: number; at: number } | { what: 'addons'; line: number; at: number | 'all' };

const priceOf = (l: Line) => thing(l.of).variants?.[l.values.join()]?.price ?? thing(l.of).price;
const taken = (o: Extras) => Object.entries(o).filter(([, n]) => n > 0);
const amountOf = (l: Line) => l.ones.reduce((sum, o) => sum + priceOf(l) + taken(o).reduce((s, [id, n]) => s + n * thing(id).price, 0), 0);
/** Lines of the same thing with the same values and picks are one. */
const merge = (lines: Line[]) =>
    lines.reduce<Line[]>((done, l) => {
        const same = done.find((d) => d.of === l.of && `${d.values}|${d.picks}` === `${l.values}|${l.picks}`);

        return same ? done.map((d) => (d === same ? { ...d, ones: [...d.ones, ...l.ones] } : d)) : [...done, l];
    }, []);
const refused = (l: Line, id: string) => notWith(thing(l.of), id, l.values);
/** What is not offered for the values comes off. */
const allowed = (l: Line): Line => ({ ...l, ones: l.ones.map((o) => Object.fromEntries(taken(o).filter(([id]) => !refused(l, id)))) });
const comingOff = (l: Line) => [...new Set(l.ones.flatMap((o) => taken(o).map(([id]) => id)))].filter((id) => refused(l, id)).map(thing);

const START: Line[] = [
    { key: 1, of: 'full', values: [], picks: ['ariel', 'downy'], ones: [{}] },
    { key: 2, of: 'shoes', values: ['Deep', 'White'], picks: [], ones: [{}, { repel: 1, sole: 1 }] },
];
/** The sale it opens with, without what Prices does not offer any more. */
const started = () => START.map((l) => allowed({ ...l, ones: l.ones.map((o) => Object.fromEntries(Object.entries(o).filter(([id]) => thing(l.of).addOns?.some((a) => a.id === id)))) }));

export default function Counter() {
    const [lines, setLines] = useState(started);
    const [open, setOpen] = useState<Open>();
    const [payBy, setPayBy] = useState('Cash');
    const [next, setNext] = useState(3);
    const line = open && 'line' in open ? lines.find((l) => l.key === open.line) : undefined;
    const set = (key: number, change: Partial<Line>) => setLines(lines.map((l) => (l.key === key ? { ...l, ...change } : l)));
    const close = () => {
        setLines(merge(lines.map(allowed)));
        setOpen(undefined);
    };
    const add = (t: Thing, values: string[] = []) => {
        setLines(merge([...lines, { key: next, of: t.id, values, picks: (t.parts ?? []).filter((p) => p.name).map((p) => p.items[0]), ones: [{}] }]));
        setNext(next + 1);
        setOpen(undefined);
    };
    const pickValue = (t: Thing, at: number, value: string) => {
        if (open?.what !== 'variant') {
            return;
        }

        const values = (t.options ?? []).map((_, i) => (i === at ? value : open.values[i]));

        if (line) {
            const changed = lines.map((l) => (l === line ? { ...l, values } : l));
            const last = values.length === 1;
            setLines(last ? merge(changed.map(allowed)) : changed);
            setOpen(last ? undefined : { ...open, values });
        } else if (values.every(Boolean)) {
            add(t, values);
        } else {
            setOpen({ ...open, values });
        }
    };
    const total = lines.reduce((sum, l) => sum + amountOf(l), 0);
    const count = (t: Thing) => lines.filter((l) => l.of === t.id).reduce((n, l) => n + l.ones.length, 0);

    return (
        <div className="grid items-start gap-4 min-[821px]:grid-cols-[minmax(0,1fr)_20.625rem] wide:grid-cols-[minmax(0,1fr)_23.25rem]">
            <section aria-label="Items" className="grid min-w-0 grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-1 min-[821px]:-mx-3 phone:grid-cols-2">
                {ITEMS.filter((t) => !t.addOnOnly).map((t) => (
                    <Button key={t.id} type="button" variant="ghost" disabled={t.onHand === 0} onClick={() => (t.options ? setOpen({ what: 'variant', of: t.id, values: [] }) : add(t))} className="relative flex-col items-start justify-start gap-0 rounded-lg p-3 text-left font-normal whitespace-normal hover:bg-muted active:bg-accent phone:p-2">
                        <ThingPicture of={t} className="mb-2.5 w-full shadow-[0_8px_24px_rgba(0,0,0,.4)]" />
                        <span className="font-bold wrap-anywhere">{t.name}</span>
                        <span className="text-sm text-muted-foreground">{priceRange(t)}</span>
                        {t.onHand !== undefined && <span className={t.onHand ? 'text-sm text-muted-foreground' : 'text-sm font-semibold text-warning'}>{t.onHand ? `${t.onHand} on hand` : 'None on hand'}</span>}
                        {count(t) > 0 && <span className="absolute top-5 right-5 grid h-7.5 min-w-7.5 place-items-center rounded-full bg-primary px-1.5 font-bold text-primary-foreground shadow-lg">{count(t)}</span>}
                    </Button>
                ))}
            </section>
            <div className="flex flex-col gap-3 rounded-[10px] bg-[#1c1c1c] p-4.5 min-[821px]:sticky min-[821px]:top-4">
                <p>
                    <span className="block text-sm text-muted-foreground">Total</span>
                    <strong className="block text-[2.625rem] leading-[1.1] font-bold tracking-[-.05em] tabular-nums">{pesos(total)}</strong>
                </p>
                {lines.length === 0 && <p className="py-2 text-muted-foreground">Pick an item to start.</p>}
                <ul aria-label="This sale" className="flex flex-col gap-5 empty:hidden">
                    {lines.map((l) => {
                        const t = thing(l.of);
                        const resize = (n: number) => set(l.key, { ones: Array.from({ length: Math.max(1, n) }, (_, i) => l.ones[i] ?? {}) });
                        const remove = (at?: number) => setLines(l.ones.length === 1 || at === undefined ? lines.filter((o) => o !== l) : lines.map((o) => (o === l ? { ...l, ones: l.ones.filter((_, i) => i !== at) } : o)));

                        return (
                            <li key={l.key} className="flex flex-col gap-2">
                                <div className="flex items-start gap-2.5">
                                    <ThingPicture of={t} size={44} className="tablet:hidden" />
                                    <div className="min-w-0 flex-1">
                                        <p className="font-bold wrap-anywhere">{t.name}</p>
                                        {t.options && (
                                            <Button type="button" variant="ghost" size="sm" aria-label={`${t.name}, ${l.values.join(', ')}, change`} className="-ml-2 h-7 gap-1 px-2 font-normal" onClick={() => setOpen({ what: 'variant', of: t.id, values: l.values, line: l.key })}>
                                                {l.values.join(', ')}
                                                <ChevronDown />
                                            </Button>
                                        )}
                                        <p className="text-sm text-muted-foreground tabular-nums">{pesos(priceOf(l) * l.ones.length)}</p>
                                    </div>
                                    <QuantityField id={`line-${l.key}`} itemName={t.name} value={String(l.ones.length)} onChange={(v) => resize(Number.parseInt(v, 10) || 1)} onDone={() => {}} onLess={() => remove(l.ones.length - 1)} onRemove={() => remove()} hasMore invalid={false} />
                                </div>
                                {t.parts && (
                                    <div className="flex flex-col gap-2 pl-5">
                                        <p className="text-sm text-muted-foreground">{t.parts.filter((p) => !p.name).map((p) => thing(p.items[0]).name).join(', ')}</p>
                                        <div className="flex flex-wrap gap-2">
                                            {t.parts.filter((p) => p.name).map((p, at) => (
                                                <Button key={p.name} type="button" variant="secondary" aria-label={`${p.name}: ${thing(l.picks[at]).name}, change`} className="h-13 w-full justify-start gap-2.5 rounded-lg bg-white/10 pr-3 pl-1.5 hover:bg-white/15" onClick={() => setOpen({ what: 'choice', line: l.key, at })}>
                                                    <ThingPicture of={thing(l.picks[at])} size={36} />
                                                    <span className="flex flex-col items-start leading-tight">
                                                        <span className="text-sm font-normal text-muted-foreground">{p.name}</span>
                                                        {thing(l.picks[at]).name}
                                                    </span>
                                                    <ChevronDown className="ml-auto" />
                                                </Button>
                                            ))}
                                        </div>
                                    </div>
                                )}
                                {t.addOns && (
                                    <ul className="flex flex-col gap-3 pl-5">
                                        {l.ones.map((o, at) => (
                                            <li key={at} className="flex items-start gap-2">
                                                {l.ones.length > 1 && <span className="mt-1.5 grid h-8 min-w-8 place-items-center rounded-full bg-[#383838] px-1 text-sm font-bold tabular-nums">{at + 1}</span>}
                                                <div className="flex min-w-0 flex-1 flex-col gap-1.5">
                                                    {taken(o).map(([id, n]) => (
                                                        <p key={id} className="flex min-h-9 items-center gap-2.5 text-sm">
                                                            <ThingPicture of={thing(id)} size={32} />
                                                            <span className="flex-1 font-semibold">{n > 1 ? `${n} × ${thing(id).name}` : thing(id).name}</span>
                                                            <span className="tabular-nums">{pesos(n * thing(id).price)}</span>
                                                        </p>
                                                    ))}
                                                    <div className="flex flex-wrap gap-1.5">
                                                        <Button type="button" variant="outline" className="gap-1.5 px-2.5 text-sm">
                                                            <Camera />
                                                            Add photo
                                                        </Button>
                                                        <Button type="button" variant="outline" className="gap-1.5 px-2.5 text-sm" onClick={() => setOpen({ what: 'addons', line: l.key, at })}>
                                                            <Plus />
                                                            Add-ons
                                                        </Button>
                                                    </div>
                                                </div>
                                                {l.ones.length > 1 && (
                                                    <Button type="button" variant="ghost" size="icon" aria-label={`Remove ${t.name} ${at + 1}`} onClick={() => remove(at)}>
                                                        <X />
                                                    </Button>
                                                )}
                                            </li>
                                        ))}
                                    </ul>
                                )}
                            </li>
                        );
                    })}
                </ul>
                <ToggleGroup type="single" variant="outline" aria-label="Paid by" value={payBy} onValueChange={(v) => v && setPayBy(v)} className="w-full">
                    {['Cash', 'GCash', 'Pay later'].map((m) => (
                        <ToggleGroupItem key={m} value={m} className="h-11 flex-1">
                            {m}
                        </ToggleGroupItem>
                    ))}
                </ToggleGroup>
                <Button type="button" disabled={lines.length === 0} onClick={() => setLines([])}>
                    Record sale
                </Button>
            </div>
            {open?.what === 'variant' && (
                <VariantPicking
                    of={thing(open.of)}
                    picked={open.values}
                    onPick={(at, v) => pickValue(thing(open.of), at, v)}
                    onClose={close}
                    foot={
                        line && open.values.length > 1 ? (
                            <>
                                <p>
                                    <strong className="text-xl font-bold tabular-nums">{pesos(priceOf(line))}</strong>
                                    {comingOff(line).map((t) => (
                                        <span key={t.id} className="block text-sm font-semibold text-warning">
                                            {t.name} comes off: not with {refused(line, t.id)}
                                        </span>
                                    ))}
                                </p>
                                <Button type="button" className="min-w-32" onClick={close}>
                                    Done
                                </Button>
                            </>
                        ) : undefined
                    }
                />
            )}
            {open?.what === 'choice' && line && (
                <ChoicePicking
                    of={thing(line.of)}
                    name={thing(line.of).parts!.filter((p) => p.name)[open.at].name!}
                    items={thing(line.of).parts!.filter((p) => p.name)[open.at].items}
                    picked={line.picks[open.at]}
                    onPick={(id) => {
                        setLines(merge(lines.map((l) => (l === line ? { ...l, picks: l.picks.map((p, i) => (i === open.at ? id : p)) } : l))));
                        setOpen(undefined);
                    }}
                    onClose={close}
                />
            )}
            {open?.what === 'addons' && line && <AddOnPicking of={thing(line.of)} values={line.values} ones={line.ones} at={open.at} onAt={(at) => setOpen({ ...open, at })} onChange={(ones) => set(line.key, { ones })} onClose={close} />}
        </div>
    );
}
