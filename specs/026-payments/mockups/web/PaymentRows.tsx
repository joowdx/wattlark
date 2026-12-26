import { Banknote, ImageOff } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { DAYS, pesos } from './data';
import type { Payment } from './data';
import Note, { hasNote } from './Note';
import ReceiptPicture from './Receipt';

/** One table for all days. Every row has the same height and the same place for each thing, whatever there is to say. */
export default function PaymentRows({ rows, onOpen, onTick }: { rows: Payment[]; onOpen: (id: string) => void; onTick: (id: string, on: boolean) => void }) {
    return (
        <Table role="table" aria-label="Payments" className="phone:block min-[821px]:table-fixed">
            <TableHeader role="rowgroup" className="phone:sr-only">
                <TableRow role="row" className="hover:bg-transparent">
                    <TableHead role="columnheader" className="w-26">Time</TableHead>
                    <TableHead role="columnheader">Payment</TableHead>
                    <TableHead role="columnheader" className="w-56 tablet:w-48">Paid by</TableHead>
                    <TableHead role="columnheader" className="w-30 text-right">Amount</TableHead>
                    <TableHead role="columnheader" className="w-28 text-center">Received</TableHead>
                </TableRow>
            </TableHeader>
            {Object.entries(DAYS).map(([day, name]) => {
                const ofDay = rows.filter((p) => p.day === day);

                return ofDay.length > 0 && (
                    <TableBody key={day} role="rowgroup" className="phone:block">
                        <TableRow role="row" className="hover:bg-transparent phone:block">
                            <TableHead role="rowheader" scope="rowgroup" colSpan={5} className="h-auto px-3 pt-7 pb-2 text-lg font-bold whitespace-normal text-foreground phone:block phone:px-0">
                                <span className="flex items-baseline justify-between gap-3">
                                    {name}
                                    <span aria-hidden="true" className="hidden shrink-0 text-sm font-normal text-muted-foreground phone:inline">Received</span>
                                </span>
                            </TableHead>
                        </TableRow>
                        {ofDay.map((p) => <PaymentRow key={p.id} payment={p} onOpen={() => onOpen(p.id)} onTick={(on) => onTick(p.id, on)} />)}
                    </TableBody>
                );
            })}
        </Table>
    );
}

function PaymentRow({ payment: p, onOpen, onTick }: { payment: Payment; onOpen: () => void; onTick: (on: boolean) => void }) {
    const cash = p.method === 'Cash';
    const sold = p.sold !== p.what && p.sold;

    return (
        <TableRow role="row" className="relative phone:grid phone:grid-cols-[minmax(0,1fr)_auto_2.75rem] phone:items-center phone:gap-x-2 phone:py-2.5">
            <TableCell role="cell" className="rounded-l-md text-muted-foreground tabular-nums phone:hidden">{p.time}</TableCell>
            <TableCell role="cell" className="phone:p-0">
                <span className="flex min-h-12 items-center gap-3">
                    <Thumb payment={p} />
                    <span className="flex min-w-0 flex-1 flex-col">
                        {/* The button reaches over the whole row, so a tap anywhere but on the tick opens it. */}
                        <Button variant="link" onClick={onOpen} className="h-auto min-h-0! justify-start p-0 text-base leading-6 font-semibold text-foreground after:absolute after:inset-0 after:rounded-md focus-visible:ring-0 focus-visible:after:ring-2 focus-visible:after:ring-ring focus-visible:after:ring-inset">
                            <span className="truncate">{p.what}</span>
                        </Button>
                        {(sold || hasNote(p)) && (
                            <span className="flex min-w-0 items-center gap-3 text-sm text-muted-foreground">
                                <Note payment={p} />
                                {sold && <span className={`truncate ${hasNote(p) ? 'phone:hidden' : ''}`}>{sold}</span>}
                            </span>
                        )}
                        <span className="hidden truncate text-sm text-muted-foreground tabular-nums phone:block">{p.time}, {p.method}</span>
                    </span>
                </span>
            </TableCell>
            <TableCell role="cell" className="phone:hidden">
                {p.method}
                {p.ref && <span className="block truncate text-sm text-muted-foreground tabular-nums">{p.ref}</span>}
            </TableCell>
            <TableCell role="cell" className={`text-right font-semibold tabular-nums phone:p-0 ${p.off ? 'text-muted-foreground line-through' : ''}`}>{pesos(p.amount)}</TableCell>
            <TableCell role="cell" className="rounded-r-md py-0 text-center phone:p-0">
                {!cash && (
                    <span className="relative z-10 inline-grid size-11 place-items-center align-middle">
                        <Checkbox aria-label={`Received, ${p.what}`} checked={!!p.received} onCheckedChange={(on) => onTick(on === true)} className="after:absolute after:inset-0" />
                    </span>
                )}
            </TableCell>
        </TableRow>
    );
}

/** The receipt, or why there is none, in the same place and size. */
export function Thumb({ payment: p }: { payment: Payment }) {
    const Icon = p.method === 'Cash' ? Banknote : ImageOff;

    return p.receipt ? (
        <ReceiptPicture of={p.receipt} className="h-12! w-9! shrink-0 rounded-sm" />
    ) : (
        <span className="grid h-12 w-9 shrink-0 place-items-center rounded-sm bg-white/7 text-muted-foreground" aria-hidden="true"><Icon className="size-4" /></span>
    );
}
