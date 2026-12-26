import { useState } from 'react';
import Choice from '@/components/Choice';
import { QuantityField } from '@/components/SaleLineFields';
import { Button } from '@/components/ui/button';
import { FieldLabel } from '@/components/ui/field';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { ITEMS, ThingPicture, pesos, short, thing } from './data';
import type { Thing } from './data';

type Line = { key: number; of: string; picks: string[]; quantity: string };
const units = (l: Line) => Number.parseInt(l.quantity, 10) || 0;
const usual = (t: Thing) => (t.parts ?? []).map((p) => p.usual);

/** Two lines of the same thing with the same picks are one (research R8). */
const merge = (lines: Line[]) =>
    lines.reduce<Line[]>((done, l) => {
        const same = done.find((d) => d.of === l.of && d.picks.join() === l.picks.join());

        return same ? done.map((d) => (d === same ? { ...d, quantity: String(units(d) + units(l)) } : d)) : [...done, l];
    }, []);

export default function Counter({ packages }: { packages: Thing[] }) {
    const machine = (t: Thing) => t.kind === 'washer' || t.kind === 'dryer';
    const all = [...ITEMS.filter(machine), ...packages, ...ITEMS.filter((t) => !machine(t))];
    const [lines, setLines] = useState<Line[]>([]);
    const [payBy, setPayBy] = useState('cash');
    const [next, setNext] = useState(1);
    const total = lines.reduce((sum, l) => sum + units(l) * thing(l.of, all).price, 0);
    const pick = (t: Thing) => {
        setLines(merge([...lines, { key: next, of: t.id, picks: usual(t), quantity: '1' }]));
        setNext(next + 1);
    };
    const count = (t: Thing) => lines.filter((l) => l.of === t.id).reduce((n, l) => n + units(l), 0);

    return (
        <div className="grid items-start gap-4 min-[821px]:grid-cols-[minmax(0,1fr)_20.625rem] wide:grid-cols-[minmax(0,1fr)_23.25rem]">
            <section aria-label="Items" className="grid min-w-0 grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-1 min-[821px]:-mx-3 phone:grid-cols-2">
                {all.map((t) => (
                    <Button key={t.id} type="button" variant="ghost" onClick={() => pick(t)} className="relative flex-col items-start justify-start gap-0 rounded-lg p-3 text-left font-normal whitespace-normal hover:bg-muted active:bg-accent phone:p-2">
                        <ThingPicture of={t} className="mb-2.5 shadow-[0_8px_24px_rgba(0,0,0,.4)]" />
                        <span className="font-bold wrap-anywhere">{t.name}</span>
                        <span className="text-sm text-muted-foreground">{pesos(t.price)}</span>
                        {t.parts && <span className="line-clamp-2 text-sm text-muted-foreground">{short(t.parts)}</span>}
                        {t.onHand !== undefined && <span className="text-sm text-muted-foreground">{t.onHand} on hand</span>}
                        {count(t) > 0 && (
                            <span className="absolute top-5 right-5 grid h-7.5 min-w-7.5 place-items-center rounded-full bg-primary px-1.5 font-bold text-primary-foreground shadow-lg">
                                {count(t)}
                                <span className="sr-only"> in this sale</span>
                            </span>
                        )}
                    </Button>
                ))}
            </section>
            <div className="flex flex-col gap-3 rounded-[10px] bg-[#1c1c1c] p-4.5 min-[821px]:sticky min-[821px]:top-4">
                <p>
                    <span className="block text-sm text-muted-foreground">Total</span>
                    <strong className="block text-[2.625rem] leading-[1.1] font-bold tracking-[-.05em] tabular-nums">{pesos(total)}</strong>
                </p>
                {lines.length === 0 && <p className="py-2 text-muted-foreground">Pick an item to start.</p>}
                <ul aria-label="This sale" className="flex flex-col gap-4 empty:hidden">
                    {lines.map((l) => {
                        const t = thing(l.of, all);
                        const set = (change: Partial<Line>) => setLines(merge(lines.map((o) => (o.key === l.key ? { ...o, ...change } : o))));

                        return (
                            <li key={l.key} className="flex flex-col gap-2">
                                <div className="flex items-center gap-2.5">
                                    <ThingPicture of={t} size={44} className="tablet:hidden" />
                                    <div className="min-w-0 flex-1">
                                        <p className="font-bold wrap-anywhere">{t.name}</p>
                                        <p className="text-sm text-muted-foreground tabular-nums">{pesos(units(l) * t.price)}</p>
                                    </div>
                                    <QuantityField id={`line-${l.key}`} itemName={t.name} value={l.quantity} onChange={(quantity) => set({ quantity })} onRemove={() => setLines(lines.filter((o) => o !== l))} invalid={false} />
                                </div>
                                {t.parts && (
                                    <div className="flex flex-col gap-2 pl-13.5 tablet:pl-0">
                                        <p className="text-sm text-muted-foreground">{short(t.parts.filter((p) => p.name === null))}</p>
                                        {t.parts.map(
                                            (p, i) =>
                                                p.name !== null && (
                                                    <div key={i}>
                                                        <FieldLabel htmlFor={`line-${l.key}-${i}`} className="sr-only">
                                                            {p.name} in {t.name}
                                                        </FieldLabel>
                                                        <Choice
                                                            id={`line-${l.key}-${i}`}
                                                            className="w-full"
                                                            value={l.picks[i]}
                                                            onValueChange={(v) => set({ picks: l.picks.map((o, at) => (at === i ? v : o)) })}
                                                            options={p.items.map((id) => {
                                                                const { name, onHand } = thing(id);

                                                                return { value: id, label: `${name} · ${onHand ? `${onHand} on hand` : 'none on hand'}` };
                                                            })}
                                                        />
                                                    </div>
                                                ),
                                        )}
                                    </div>
                                )}
                            </li>
                        );
                    })}
                </ul>
                <ToggleGroup type="single" variant="outline" aria-label="Paid by" value={payBy} onValueChange={(v) => v && setPayBy(v)} className="w-full">
                    {['cash', 'GCash', 'Pay later'].map((m) => (
                        <ToggleGroupItem key={m} value={m} className="h-11 flex-1">
                            {m === 'cash' ? 'Cash' : m}
                        </ToggleGroupItem>
                    ))}
                </ToggleGroup>
                <Button type="button" disabled={lines.length === 0} onClick={() => setLines([])}>
                    Record sale
                </Button>
            </div>
        </div>
    );
}
