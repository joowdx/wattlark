import { Search } from 'lucide-react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import DataTable from '@/components/DataTable';
import type { Column } from '@/components/DataTable';
import DateField from '@/components/DateField';
import Empty from '@/components/Empty';
import Filters from '@/components/Filters';
import StatTile from '@/components/StatTile';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { DAYS, hasNumber, pesos } from './data';
import type { Payment } from './data';
import ReceiptPicture from './Receipt';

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
    const columns: Column<Payment>[] = [
        { key: 'time', label: 'Time', cell: (p) => <span className="whitespace-nowrap tabular-nums">{p.time}</span> },
        {
            key: 'for', label: 'For', long: true,
            cell: (p) => (
                <Button variant="link" className="h-auto min-h-11 justify-start p-0 text-left font-semibold whitespace-normal text-foreground" onClick={() => onOpen(p.id, rows.map((r) => r.id))}>
                    {p.what}
                </Button>
            ),
        },
        { key: 'method', label: 'Paid by', cell: (p) => p.method },
        {
            key: 'amount', label: 'Amount', align: 'end',
            cell: (p) => <span className={`font-semibold tabular-nums ${p.off ? 'text-muted-foreground line-through' : ''}`}>{pesos(p.amount)}</span>,
        },
        { key: 'reference', label: 'Reference', cell: (p) => p.ref && <span className="tabular-nums">{p.ref}</span> },
        {
            key: 'receipt', label: 'Receipt', long: true,
            cell: (p) =>
                p.method === 'Cash' ? null : (
                    <span className="flex flex-wrap items-center gap-2">
                        {p.receipt && (
                            <Button variant="ghost" aria-label={`Receipt of ${p.what}`} className="h-12 w-9 overflow-hidden rounded-md p-0" onClick={() => onOpen(p.id, rows.map((r) => r.id))}>
                                <ReceiptPicture of={p.receipt} className="h-12! w-9!" />
                            </Button>
                        )}
                        {p.wrong?.map(([short]) => <Badge key={short} variant="outline" className={p.received ? '' : 'text-warning'}>{short}</Badge>)}
                        {p.off && <Badge variant="destructive">{p.off}</Badge>}
                        {p.source === 'typed' && <Badge variant="outline">Typed, no photo</Badge>}
                        {p.photo === 'waiting' && <span className="text-sm text-muted-foreground">Photo not arrived yet</span>}
                    </span>
                ),
        },
        {
            key: 'received', label: 'Received',
            cell: (p) =>
                p.method === 'Cash' ? null : (
                    <span className="inline-grid size-11 place-items-center">
                        <Checkbox aria-label={`Received, ${p.what}`} checked={!!p.received} onCheckedChange={(on) => tick(p.id, on === true)} />
                    </span>
                ),
        },
    ];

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
            <div data-days className="flex flex-col gap-6">
                {Object.entries(DAYS).map(([day, name]) => {
                    const ofDay = rows.filter((p) => p.day === day);

                    return ofDay.length > 0 && (
                        <section key={day}>
                            <h2 className="mb-2 text-lg font-bold">{name}</h2>
                            <DataTable label={`Payments, ${name}`} rows={ofDay} rowKey={(p) => p.id} columns={columns} />
                        </section>
                    );
                })}
                {rows.length === 0 && (!searching || enough) && <Empty>{searching ? 'No payment has this number. One without a reference, or still on a device, cannot be found.' : 'No payments here.'}</Empty>}
            </div>
        </>
    );
}
