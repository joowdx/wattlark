import { ChevronLeft, ChevronRight, TriangleAlert } from 'lucide-react';
import type { ReactNode } from 'react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { DAYS, pesos } from './data';
import type { Payment } from './data';
import ReceiptPicture from './Receipt';

const NO_PHOTO = { waiting: 'The photo has not arrived yet.', erased: 'The photo was erased after 90 days.' };

/** One payment with its receipt, and the way to the next one. */
export default function PaymentSheet({ payment: p, at, of, onStep, onTick, onClose }: { payment: Payment; at: number; of: number; onStep: (by: number) => void; onTick: (on: boolean) => void; onClose: () => void }) {
    const r = p.receipt;

    return (
        <Sheet open onOpenChange={(open) => !open && onClose()}>
            <SheetContent
                className="w-full gap-0 sm:max-w-4xl"
                onKeyDown={(e) => {
                    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];

                    if (by) {
                        onStep(by);
                    }
                }}
            >
                <SheetHeader className="pr-14">
                    <SheetTitle className="flex flex-wrap items-center gap-2 text-2xl tabular-nums">
                        {pesos(p.amount)} <span className="font-normal text-muted-foreground">{p.method}</span>
                        {p.off && <Badge variant="destructive">{p.off}, not counted</Badge>}
                    </SheetTitle>
                    <SheetDescription>{p.what}. {DAYS[p.day].replace(/^(Today|Yesterday), /, '')}, {p.time}</SheetDescription>
                </SheetHeader>
                <div className="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-4 pb-4 sm:flex-row sm:items-start">
                    {r ? (
                        <ReceiptPicture of={r} className="aspect-3/4 w-full shrink-0 rounded-lg sm:w-1/2" />
                    ) : (
                        <p className="grid min-h-40 w-full shrink-0 place-items-center sm:w-1/2 rounded-lg bg-white/5 p-6 text-center text-muted-foreground">{p.method === 'Cash' ? 'Cash has no receipt.' : p.photo && p.photo !== 'here' ? NO_PHOTO[p.photo] : 'No photo was taken.'}</p>
                    )}
                    <div className="flex min-w-0 shrink-0 flex-col gap-5 sm:flex-1">
                        {p.wrong?.map(([short, whole]) => (
                            <p key={short} className="flex gap-2.5 rounded-lg bg-warning/15 p-3 font-semibold text-warning">
                                <TriangleAlert className="mt-0.5 size-5 shrink-0" aria-hidden="true" />
                                {whole}
                            </p>
                        ))}
                        <Facts title="Recorded">
                            <Fact name="Reference">{p.ref}</Fact>
                            {p.source && p.source !== 'read' && <Fact name="Number was">{p.source}</Fact>}
                            <Fact name="Account shown">{p.account}</Fact>
                            <Fact name="Sold">{p.sold}</Fact>
                            <Fact name="Taken by">{p.by}</Fact>
                            <Fact name="Arrived">{p.arrived}</Fact>
                        </Facts>
                        {r && (
                            <Facts title="Read from the receipt">
                                <Fact name="Amount">{pesos(r.amount)}{r.fee ? `, and ${pesos(r.fee)} fee` : ''}</Fact>
                                <Fact name="Date and time">{r.when}</Fact>
                                <Fact name="Main reference">{r.ref}</Fact>
                                <Fact name="InstaPay number">{r.instapay ?? 'Not on the receipt'}</Fact>
                                <Fact name="Paid to">{[r.to, r.toName].filter(Boolean).join(', ')}</Fact>
                            </Facts>
                        )}
                        <div className="flex flex-wrap gap-2">
                            <Button variant="outline" size="sm">Go to the sale</Button>
                            {p.later && !p.off && <Button variant="outline" size="sm">Undo payment</Button>}
                        </div>
                    </div>
                </div>
                <div className="flex flex-wrap items-center gap-3 border-t p-4">
                    {p.method === 'Cash' ? (
                        <p className="mr-auto text-sm text-muted-foreground">Cash is counted when the shift closes.</p>
                    ) : (
                        <Label htmlFor="received" className="mr-auto flex min-h-11 items-center gap-3 text-base">
                            <Checkbox id="received" checked={!!p.received} onCheckedChange={(on) => onTick(on === true)} />
                            <span>
                                Received
                                <span className="block text-sm font-normal text-muted-foreground">{p.received ?? 'Tick it when you see it in your account'}</span>
                            </span>
                        </Label>
                    )}
                    <span className="text-sm text-muted-foreground tabular-nums">{at + 1} of {of}</span>
                    <Button variant="secondary" size="sm" disabled={at === 0} onClick={() => onStep(-1)}><ChevronLeft />Previous</Button>
                    <Button variant="secondary" size="sm" disabled={at === of - 1} onClick={() => onStep(1)}>Next<ChevronRight /></Button>
                </div>
            </SheetContent>
        </Sheet>
    );
}

function Facts({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section>
            <h3 className="mb-1.5 font-bold">{title}</h3>
            <dl className="grid grid-cols-[8.5rem_minmax(0,1fr)] gap-x-3 gap-y-1.5 text-sm">{children}</dl>
        </section>
    );
}

function Fact({ name, children }: { name: string; children?: ReactNode }) {
    return children ? (
        <>
            <dt className="text-muted-foreground">{name}</dt>
            <dd className="font-semibold wrap-anywhere tabular-nums">{children}</dd>
        </>
    ) : null;
}
