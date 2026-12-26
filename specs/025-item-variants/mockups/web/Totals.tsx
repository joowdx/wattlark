import { ChevronRightIcon } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import DataTable from '@/components/DataTable';
import Named from '@/components/Named';
import PageHeader from '@/components/PageHeader';
import SalesPicture from '@/components/SalesPicture';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { ITEM_KINDS } from '@/lib/labels';
import { cn } from '@/lib/utils';
import { ThingPicture, pesos } from './data';
import type { Thing } from './data';

type Sold = { of: string; quantity: number; amount: number; variants?: [name: string, quantity: number, amount: number][] };
type Shown = Sold & { variant?: string; last?: boolean };

const SOLD: Sold[] = [
    { of: 'wash', quantity: 212, amount: 1484000 },
    { of: 'shoes', quantity: 9, amount: 279100, variants: [['Basic, Colored', 3, 59700], ['Basic, White', 1, 24900], ['Deep, White', 3, 104700], ['Premium, White', 2, 89800]] },
    { of: 'spray', quantity: 31, amount: 476000, variants: [['100 ml', 11, 132000], ['200 ml', 13, 260000], ['Without a variant', 7, 84000]] },
    { of: 'wire', quantity: 5, amount: 29500, variants: [['Red, 5 m', 1, 4500], ['Black, 5 m', 2, 9000], ['Black, 10 m', 2, 16000]] },
    { of: 'bag', quantity: 6, amount: 36000 },
];
const TOTAL = SOLD.reduce((sum, s) => sum + s.amount, 0);

/** What each item sold: one row with the sum, which opens to its variants (AS6-3, AS6-4). */
export default function Totals({ things }: { things: Thing[] }) {
    const [open, setOpen] = useState(['spray']);
    const [view, setView] = useState('As sold');
    const thing = (id: string) => things.find((t) => t.id === id)!;
    const shown = SOLD.flatMap((s): Shown[] => [s, ...(open.includes(s.of) ? (s.variants ?? []) : []).map(([variant, quantity, amount], i, all) => ({ of: s.of, variant, quantity, amount, last: i === all.length - 1 }))]);
    const figure = (r: Shown, value: ReactNode) => (r.variant ? <span className="text-muted-foreground">{value}</span> : value);
    const isOpen = (r: Shown) => open.includes(r.of);

    return (
        <>
            <PageHeader label="Sales" title="Items" picture={<SalesPicture page="items" />}>
                <p>
                    {SOLD.length} items · {pesos(TOTAL)}
                </p>
                <p className="text-sm text-muted-foreground">What sold and for how much, without voids.</p>
            </PageHeader>
            <ToggleGroup type="single" variant="outline" aria-label="Count" value={view} onValueChange={(v) => v && setView(v)}>
                {['As sold', 'By item'].map((v) => (
                    <ToggleGroupItem key={v} value={v} className="h-11 px-4 data-[state=on]:text-primary data-[state=on]:inset-ring-2 data-[state=on]:inset-ring-primary">
                        {v}
                    </ToggleGroupItem>
                ))}
            </ToggleGroup>
            <DataTable
                label="Items sold"
                rows={shown}
                rowKey={(r) => `${r.of}/${r.variant ?? ''}`}
                rowProps={(r) => (r.variants && isOpen(r) ? ({ 'data-group': 'head' } as object) : r.variant ? ({ 'data-group': r.last ? 'last' : 'in' } as object) : {})}
                columns={[
                    {
                        key: 'item',
                        label: 'Item',
                        cell: (r) =>
                            r.variant ? (
                                <span className="block pl-13.5 font-semibold phone:pl-0">{r.variant}</span>
                            ) : (
                                <div className="flex items-center gap-2 phone:justify-between">
                                    <Named picture={<ThingPicture of={thing(r.of)} size={42} />} notes={ITEM_KINDS[thing(r.of).kind]}>
                                        {thing(r.of).name}
                                    </Named>
                                    {r.variants && (
                                        <Button type="button" variant="ghost" size="icon" aria-expanded={isOpen(r)} aria-label={`Variants of ${thing(r.of).name}`} onClick={() => setOpen(isOpen(r) ? open.filter((o) => o !== r.of) : [...open, r.of])}>
                                            <ChevronRightIcon className={cn('transition-transform', isOpen(r) && 'rotate-90')} />
                                        </Button>
                                    )}
                                </div>
                            ),
                        foot: 'Total',
                    },
                    { key: 'sold', label: 'Sold', align: 'end', cell: (r) => figure(r, r.quantity) },
                    { key: 'amount', label: 'Amount', align: 'end', cell: (r) => figure(r, pesos(r.amount)), foot: pesos(TOTAL) },
                ]}
            />
        </>
    );
}
