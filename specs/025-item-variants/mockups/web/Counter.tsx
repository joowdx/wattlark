import { SearchIcon, XIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import PageHeader from '@/components/PageHeader';
import SalesPicture from '@/components/SalesPicture';
import { QuantityField } from '@/components/SaleLineFields';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { VariantPicking } from '../../../024-add-ons/mockups/web/Picking';
import type { Thing as Drawn } from '../../../024-add-ons/mockups/web/data';
import { ThingPicture, fullName, isLow, pesos, priceRange, sellables } from './data';
import type { Sellable, Thing } from './data';

type Line = { of: Sellable; n: number };

/** Every word that is typed starts a word of the name; capitals do not count. */
const words = (text: string) => text.toLowerCase().split(/[\s,]+/).filter(Boolean);
const matches = (name: string, typed: string) => words(typed).every((w) => words(name).some((n) => n.startsWith(w)));

/** An item as 024's sheet takes it. */
const drawn = (t: Thing): Drawn => ({ ...t, options: t.options!.map((o) => [o.name, o.values]), variants: Object.fromEntries(t.variants!.filter((v) => v.on).map((v) => [v.values.join(), { price: v.price!, onHand: t.kind === 'product' ? v.onHand : undefined }])) }) as Drawn;

export default function Counter({ things }: { things: Thing[] }) {
    const [typed, setTyped] = useState('');
    const [lines, setLines] = useState<Line[]>([]);
    const [open, setOpen] = useState<{ of: Thing; values: string[] }>();
    const search = useRef<HTMLInputElement>(null);
    const sold = things.filter((t) => !t.addOnOnly);
    const all = sellables(sold);
    const nameOf = (s: Sellable) => fullName(s.thing, s.values);
    const found = all.filter((s) => matches(nameOf(s), typed));
    const add = (s: Sellable) => setLines((now) => (now.some((l) => nameOf(l.of) === nameOf(s)) ? now.map((l) => (nameOf(l.of) === nameOf(s) ? { ...l, n: l.n + 1 } : l)) : [...now, { of: s, n: 1 }]));
    const count = (t: Thing) => lines.filter((l) => l.of.thing === t).reduce((n, l) => n + l.n, 0);
    const total = lines.reduce((sum, l) => sum + l.n * l.of.price, 0);

    useEffect(() => {
        const slash = (e: KeyboardEvent) => {
            if (e.key === '/' && !(e.target as HTMLElement).closest('input, [role=dialog]')) {
                e.preventDefault();
                search.current?.focus();
            }
        };
        addEventListener('keydown', slash);

        return () => removeEventListener('keydown', slash);
    }, []);

    return (
        <>
            <PageHeader label="Sales" title="New sale" picture={<SalesPicture page="counter" />}>
                <p>No shift is open</p>
                <p className="text-sm text-muted-foreground">What you sell at the counter yourself.</p>
            </PageHeader>
            <div className="grid items-start gap-4 min-[821px]:grid-cols-[minmax(0,1fr)_20.625rem] wide:grid-cols-[minmax(0,1fr)_23.25rem]">
                <div className="flex min-w-0 flex-col gap-4">
                    <div role="search" className="relative">
                        <SearchIcon aria-hidden="true" className="pointer-events-none absolute top-1/2 left-3.5 size-5 -translate-y-1/2 text-muted-foreground" />
                        <Input ref={search} aria-label="Search items" placeholder="Search" autoComplete="off" className="px-11" value={typed} onChange={(e) => setTyped(e.target.value)} onKeyDown={(e) => e.key === 'Escape' && setTyped('')} />
                        {typed && (
                            <Button type="button" variant="ghost" size="icon" aria-label="Clear the search" className="absolute top-1/2 right-0.5 -translate-y-1/2" onClick={() => { setTyped(''); search.current?.focus(); }}>
                                <XIcon />
                            </Button>
                        )}
                    </div>
                    {words(typed).length > 0 ? (
                        <Found found={found} typed={typed} inSale={(s) => lines.find((l) => nameOf(l.of) === nameOf(s))?.n ?? 0} onPick={add} />
                    ) : (
                        <section aria-label="Items" className="grid min-w-0 grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-1 min-[821px]:-mx-3 phone:-mx-2 phone:grid-cols-2">
                            {sold.map((t) => (
                                <Button key={t.id} type="button" variant="ghost" onClick={() => (t.variants ? setOpen({ of: t, values: [] }) : add(all.find((s) => s.thing === t)!))} className="relative flex-col items-start justify-start gap-0 rounded-lg p-3 text-left font-normal whitespace-normal hover:bg-muted active:bg-accent phone:p-2">
                                    <ThingPicture of={t} className="mb-2.5 w-full shadow-[0_8px_24px_rgba(0,0,0,.4)]" />
                                    <span className="font-bold wrap-anywhere">{t.name}</span>
                                    <span className="text-sm text-muted-foreground">{priceRange(t)}</span>
                                    {t.onHand !== undefined && <OnHand of={all.find((s) => s.thing === t)!} />}
                                    {count(t) > 0 && <span className="absolute top-5 right-5 grid h-7.5 min-w-7.5 place-items-center rounded-full bg-primary px-1.5 font-bold text-primary-foreground shadow-lg">{count(t)}</span>}
                                </Button>
                            ))}
                        </section>
                    )}
                </div>
                <div className="flex flex-col gap-3 rounded-[10px] bg-[#1c1c1c] p-4.5 min-[821px]:sticky min-[821px]:top-4">
                    <p>
                        <span className="block text-sm text-muted-foreground">Total</span>
                        <strong className="block text-[2.625rem] leading-[1.1] font-bold tracking-[-.05em] tabular-nums">{pesos(total)}</strong>
                    </p>
                    {lines.length === 0 && <p className="py-2 text-muted-foreground">Pick an item to start.</p>}
                    <ul aria-label="This sale" className="flex flex-col gap-5 empty:hidden">
                        {lines.map((l) => {
                            const set = (n: number) => setLines(n < 1 ? lines.filter((o) => o !== l) : lines.map((o) => (o === l ? { ...l, n } : o)));

                            return (
                                <li key={nameOf(l.of)} className="flex items-start gap-2.5">
                                    <ThingPicture of={l.of.thing} size={44} className="tablet:hidden" />
                                    <div className="min-w-0 flex-1">
                                        <p className="font-bold wrap-anywhere">{l.of.thing.name}</p>
                                        {l.of.values.length > 0 && <p className="text-sm wrap-anywhere">{l.of.values.join(', ')}</p>}
                                        <p className="text-sm text-muted-foreground tabular-nums">{pesos(l.n * l.of.price)}</p>
                                    </div>
                                    <QuantityField id={nameOf(l.of)} itemName={nameOf(l.of)} value={String(l.n)} onChange={(v) => set(Number.parseInt(v, 10) || 1)} onDone={() => {}} onLess={() => set(l.n - 1)} onRemove={() => set(0)} hasMore={l.of.onHand === undefined || l.n < l.of.onHand} invalid={false} />
                                </li>
                            );
                        })}
                    </ul>
                    <Button type="button" disabled={lines.length === 0} onClick={() => setLines([])}>
                        Record sale
                    </Button>
                </div>
            </div>
            {open && (
                <VariantPicking
                    of={drawn(open.of)}
                    picked={open.values}
                    onPick={(at, value) => {
                        const values = open.of.options!.map((_, i) => (i === at ? value : open.values[i]));
                        const picked = all.find((s) => s.thing === open.of && s.values.join() === values.join());

                        if (picked) {
                            add(picked);
                        }

                        setOpen(picked ? undefined : { ...open, values });
                    }}
                    onClose={() => setOpen(undefined)}
                />
            )}
        </>
    );
}

/** What the search finds, each a row to tap: it adds one, a variant too, without opening its sheet. */
function Found({ found, typed, inSale, onPick }: { found: Sellable[]; typed: string; inSale: (s: Sellable) => number; onPick: (s: Sellable) => void }) {
    if (!found.length) {
        return (
            <p role="status" className="py-2 text-muted-foreground">
                Nothing found for “{typed.trim()}”.
            </p>
        );
    }

    return (
        <ul aria-label="Found" className="flex flex-col gap-1 min-[821px]:-mx-3">
            {found.map((s) => (
                <li key={fullName(s.thing, s.values)}>
                    <Button type="button" variant="ghost" disabled={s.onHand === 0} onClick={() => onPick(s)} className="h-auto min-h-16 w-full justify-start gap-3 rounded-lg px-3 py-2 text-left font-normal whitespace-normal hover:bg-muted active:bg-accent phone:px-0">
                        <ThingPicture of={s.thing} size={48} />
                        <span className="min-w-0 flex-1">
                            <span className="block font-bold wrap-anywhere">{fullName(s.thing, s.values)}</span>
                            {s.onHand !== undefined && <OnHand of={s} />}
                        </span>
                        {inSale(s) > 0 && (
                            <span className="grid h-7.5 min-w-7.5 place-items-center rounded-full bg-primary px-1.5 font-bold text-primary-foreground">
                                {inSale(s)}
                                <span className="sr-only"> in this sale</span>
                            </span>
                        )}
                        <span className="font-semibold tabular-nums">{pesos(s.price)}</span>
                    </Button>
                </li>
            ))}
        </ul>
    );
}

function OnHand({ of: { onHand = 0, low } }: { of: Sellable }) {
    const warned = onHand <= 0 || isLow(onHand, low);

    return <span className={warned ? 'text-sm font-semibold text-warning' : 'text-sm text-muted-foreground'}>{onHand <= 0 ? 'None on hand' : warned ? `Low · ${onHand} left` : `${onHand} on hand`}</span>;
}
