import { Search } from 'lucide-react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import DateField from '@/components/DateField';
import Empty from '@/components/Empty';
import Filters from '@/components/Filters';
import StatTile from '@/components/StatTile';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { hasNumber, pesos } from './data';
import type { Payment } from './data';
import PaymentRows from './PaymentRows';

const METHODS = ['Cash', 'GCash', 'Maya', 'BPI'];
export const needsLook = (p: Payment) => !!p.wrong && !p.received && !p.off;
const unreceived = (p: Payment) => p.method !== 'Cash' && !p.received && !p.off;
const SHOW = { all: () => true, look: needsLook, open: unreceived };

export default function Payments({ payments, onOpen, onTick }: { payments: Payment[]; onOpen: (id: string, among: string[]) => void; onTick: (id: string, on: boolean) => void }) {
    const [from, setFrom] = useState('2026-12-21');
    const [to, setTo] = useState('2026-12-27');
    const [method, setMethod] = useState('');
    const [show, setShow] = useState<keyof typeof SHOW>('all');
    const [stay, setStay] = useState<string[]>([]);
    const [typed, setTyped] = useState('');
    const searching = typed.trim().length > 0;
    const enough = typed.replace(/[\s-]/g, '').length >= 4;
    const within = payments.filter((p) => (!from || p.day >= from) && (!to || p.day <= to) && (!method || p.method === method));
    const rows = searching ? payments.filter((p) => enough && hasNumber(p, typed)) : within.filter((p) => SHOW[show](p) || stay.includes(p.id));
    const counted = rows.filter((p) => !p.off);
    const sum = (list: Payment[]) => pesos(list.reduce((s, p) => s + p.amount, 0));
    const tick = (id: string, on: boolean) => {
        setStay([...stay, id]);
        onTick(id, on);
    };
    return (
        <>
            <dl className="grid grid-cols-[repeat(auto-fit,minmax(10rem,1fr))] gap-3">
                {METHODS.map((m) => <StatTile key={m} label={m} value={<span className="tabular-nums">{sum(counted.filter((p) => p.method === m))}</span>} />)}
                <StatTile label="Not received yet" value={<span className="tabular-nums">{sum(rows.filter(unreceived))}</span>}>
                    <dd className="text-sm text-muted-foreground">{rows.filter(unreceived).length} payments</dd>
                </StatTile>
            </dl>
            <Filters onSubmit={(e) => e.preventDefault()}>
                <Field className="w-auto gap-1.5 max-[820px]:col-span-2 min-[821px]:w-72">
                    <FieldLabel htmlFor="number">Find a number</FieldLabel>
                    <div className="relative">
                        <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
                        <Input id="number" type="search" className="pl-9" placeholder="Reference or InstaPay" value={typed} onChange={(e) => setTyped(e.target.value)} />
                    </div>
                </Field>
                <DateField id="from" name="from" label="From" value={from} onChange={setFrom} />
                <DateField id="to" name="to" label="To" value={to} onChange={setTo} />
                <Field className="w-auto gap-1.5 min-[821px]:w-40">
                    <FieldLabel htmlFor="method">Paid by</FieldLabel>
                    <Choice id="method" value={method} onValueChange={setMethod} options={[{ value: '', label: 'Anything' }, ...METHODS.map((m) => ({ value: m, label: m }))]} />
                </Field>
            </Filters>
            {searching ? (
                <p className="text-muted-foreground">{enough ? 'Searched in all days and methods.' : 'Type at least 4 characters.'}</p>
            ) : (
                <ToggleGroup type="single" variant="outline" aria-label="Show" value={show} onValueChange={(v) => { if (v) { setShow(v as keyof typeof SHOW); setStay([]); } }} className="flex-wrap">
                    <ToggleGroupItem value="all">All</ToggleGroupItem>
                    <ToggleGroupItem value="look">Needs a look ({within.filter(needsLook).length})</ToggleGroupItem>
                    <ToggleGroupItem value="open">Not received ({within.filter(unreceived).length})</ToggleGroupItem>
                </ToggleGroup>
            )}
            {rows.length > 0 && <PaymentRows rows={rows} onOpen={(id) => onOpen(id, rows.map((r) => r.id))} onTick={tick} />}
            {rows.length === 0 && (!searching || enough) && <Empty>{searching ? 'No payment has this number. One without a reference, or still on a device, cannot be found.' : 'No payments here.'}</Empty>}
        </>
    );
}
