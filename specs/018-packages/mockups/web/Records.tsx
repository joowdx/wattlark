import { ChevronRightIcon } from 'lucide-react';
import { useState } from 'react';
import DataTable from '@/components/DataTable';
import Named from '@/components/Named';
import Row from '@/components/Row';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { cn } from '@/lib/utils';
import { ITEMS, KIND_NAMES, PACKAGES, ThingPicture, pesos, thing } from './data';
import type { Thing } from './data';

type Sold = { of: string; quantity: number; picks?: string[] };
const ALL = [...PACKAGES, ...ITEMS];
const SALES: { total: number; order?: number; paid: string; at: string; lines: Sold[] }[] = [
    { total: 21000, order: 31, paid: 'Cash', at: '2:41 PM', lines: [{ of: 'full', quantity: 1, picks: ['surf'] }, { of: 'fold', quantity: 1 }] },
    { total: 26000, order: 30, paid: 'GCash', at: '1:05 PM', lines: [{ of: 'standard', quantity: 2 }] },
    { total: 2400, paid: 'Cash', at: '12:48 PM', lines: [{ of: 'ariel', quantity: 2 }] },
];
const partsOf = ({ of, picks = [] }: Sold) => {
    let nth = 0;

    return (thing(of, ALL).parts ?? []).map((p) => ({ of: p.name === null ? p.usual : (picks[nth++] ?? p.usual), quantity: p.quantity }));
};

export function Sales() {
    return (
        <ul className="flex flex-col gap-3">
            {SALES.map((s) => (
                <Row
                    key={s.at}
                    className="[&>div]:items-start"
                    picture={<ThingPicture of={thing(s.lines[0].of, ALL)} size={64} />}
                    title={
                        <span className="flex flex-wrap items-center gap-2">
                            {pesos(s.total)}
                            {s.order && <Badge variant="outline">Order {s.order}</Badge>}
                            <Badge variant="outline">{s.paid}</Badge>
                        </span>
                    }
                    actions={<span className="text-sm text-muted-foreground">Today, {s.at}</span>}
                >
                    <ul className="text-foreground">
                        {s.lines.map((l, i) => (
                            <li key={i}>
                                {l.quantity} × {thing(l.of, ALL).name}, {pesos(l.quantity * thing(l.of, ALL).price)}
                                {partsOf(l).length > 0 && (
                                    <ul aria-label={`In ${l.quantity > 1 ? 'each ' : ''}${thing(l.of, ALL).name}`} className="flex max-w-64 flex-col gap-1.5 py-1.5 pl-5">
                                        {l.quantity > 1 && <li className="text-sm text-muted-foreground">In each</li>}
                                        {partsOf(l).map((p) => (
                                            <li key={p.of} className="flex items-center gap-2.5">
                                                <ThingPicture of={thing(p.of)} size={24} />
                                                <span className="min-w-0 flex-1 wrap-anywhere">{thing(p.of).name}</span>
                                                <span className="text-muted-foreground">× {p.quantity}</span>
                                            </li>
                                        ))}
                                    </ul>
                                )}
                            </li>
                        ))}
                    </ul>
                    <p>Jun · Counter tablet</p>
                </Row>
            ))}
        </ul>
    );
}

/** Largest remainder, the first on a tie (research R6). */
function split(total: number, weights: number[]) {
    const all = weights.reduce((a, b) => a + b, 0);
    const shares = weights.map((w) => Math.floor((total * w) / all));
    const byRemainder = weights.map((w, i) => ({ i, left: (total * w) % all })).sort((a, b) => b.left - a.left || a.i - b.i);
    byRemainder.slice(0, total - shares.reduce((a, b) => a + b, 0)).forEach(({ i }) => shares[i]++);

    return shares;
}

const DAYS: Sold[] = [
    { of: 'full', quantity: 9, picks: ['ariel'] },
    { of: 'full', quantity: 3, picks: ['surf'] },
    { of: 'standard', quantity: 21 },
    { of: 'wash', quantity: 14 },
    { of: 'hot', quantity: 3 },
    { of: 'dry', quantity: 16 },
    { of: 'ariel', quantity: 11 },
    { of: 'fold', quantity: 4 },
];
type Total = { of: Thing; quantity: number; amount: number; inside?: string };

function add(rows: Total[], of: Thing, quantity: number, amount: number, inside?: string): Total[] {
    return rows.some((r) => r.of.id === of.id)
        ? rows.map((r) => (r.of.id === of.id ? { ...r, quantity: r.quantity + quantity, amount: r.amount + amount } : r))
        : [...rows, { of, quantity, amount, inside }];
}

const shares = (s: Sold) => {
    const parts = partsOf(s);
    const money = split(s.quantity * thing(s.of, ALL).price, parts.map((p) => p.quantity * thing(p.of).price));

    return parts.map((p, i) => ({ of: thing(p.of), quantity: s.quantity * p.quantity, amount: money[i] }));
};

export function Totals() {
    const [view, setView] = useState('sold');
    const [open, setOpen] = useState<string[]>(['full']);
    const sold = DAYS.reduce<Total[]>((rows, s) => add(rows, thing(s.of, ALL), s.quantity, s.quantity * thing(s.of, ALL).price), []);
    const inside = (id: string) => DAYS.filter((s) => s.of === id).reduce<Total[]>((rows, s) => shares(s).reduce((r, p) => add(r, p.of, p.quantity, p.amount, id), rows), []);
    const items = DAYS.reduce<Total[]>((rows, s) => (partsOf(s).length ? shares(s) : [{ of: thing(s.of), quantity: s.quantity, amount: s.quantity * thing(s.of).price }]).reduce((r, p) => add(r, p.of, p.quantity, p.amount), rows), []);
    const rows = view === 'items' ? items : sold.flatMap((r) => [r, ...(open.includes(r.of.id) ? inside(r.of.id) : [])]);
    const total = sold.reduce((sum, r) => sum + r.amount, 0);

    return (
        <>
            <ToggleGroup type="single" variant="outline" aria-label="Count" value={view} onValueChange={(v) => v && setView(v)} className="self-start">
                <ToggleGroupItem value="sold" className="h-11 px-4">
                    As sold
                </ToggleGroupItem>
                <ToggleGroupItem value="items" className="h-11 px-4">
                    By item
                </ToggleGroupItem>
            </ToggleGroup>
            <DataTable
                label="Item totals"
                rows={rows}
                rowKey={(r) => `${r.inside ?? ''}${r.of.id}`}
                columns={[
                    {
                        key: 'item',
                        label: 'Item',
                        cell: (r) => (
                            <div className={cn('flex items-center gap-2', r.inside && 'pl-13 phone:pl-6')}>
                                <Named picture={<ThingPicture of={r.of} size={r.inside ? 32 : 42} />} notes={!r.inside && KIND_NAMES[r.of.kind]}>
                                    {r.of.name}
                                </Named>
                                {r.of.parts && (
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon"
                                        aria-expanded={open.includes(r.of.id)}
                                        aria-label={`What was in ${r.of.name}`}
                                        onClick={() => setOpen(open.includes(r.of.id) ? open.filter((o) => o !== r.of.id) : [...open, r.of.id])}
                                    >
                                        <ChevronRightIcon className={cn('transition-transform', open.includes(r.of.id) && 'rotate-90')} />
                                    </Button>
                                )}
                            </div>
                        ),
                        foot: 'Total',
                    },
                    { key: 'sold', label: 'Sold', align: 'end', cell: (r) => <span className={cn(r.inside && 'text-muted-foreground')}>{r.quantity}</span> },
                    { key: 'amount', label: 'Amount', align: 'end', cell: (r) => <span className={cn(r.inside && 'text-muted-foreground')}>{pesos(r.amount)}</span>, foot: pesos(total) },
                ]}
            />
            <p className="text-sm text-muted-foreground">
                {view === 'items' ? 'The money of packages is shared over their items' : 'The amounts inside a package are its price shared over its items'}, worked out from the prices then, not charged.
            </p>
        </>
    );
}
