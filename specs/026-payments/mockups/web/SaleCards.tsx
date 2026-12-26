import { ChevronRight } from 'lucide-react';
import Picture from '@/components/Picture';
import Row from '@/components/Row';
import SectionHeading from '@/components/SectionHeading';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { pesos } from './data';
import type { Payment } from './data';
import ReceiptPicture from './Receipt';

/** The same sale as its card is today and as it would be. */
export default function SaleCards({ payment: p, onOpen }: { payment: Payment; onOpen: () => void }) {
    const card = {
        className: '[&>div]:items-start',
        picture: <Picture kind="service" icon="folded" colour={3} size={64} />,
        title: <span className="flex flex-wrap items-center gap-2">{pesos(p.amount)}<Badge variant="outline">Order 17 · Nilo</Badge><Badge variant="outline">Paid later</Badge></span>,
        actions: <span className="text-sm text-muted-foreground">Dec 26, 8:50 PM</span>,
        below: <span><Button variant="outline" size="sm">Void sale</Button></span>,
    };

    return (
        <>
            <SectionHeading>As it would be</SectionHeading>
            <ul>
                <Row {...card}>
                    <p className="text-foreground">1 × Standard Wash, ₱140.00</p>
                    <p>Jun · Counter tablet</p>
                    <Button variant="secondary" className="mt-3 h-auto min-h-14 w-full max-w-xl justify-start gap-3 rounded-lg bg-white/10 py-1.5 pr-3 pl-1.5 text-left font-normal whitespace-normal text-foreground hover:bg-white/15" onClick={onOpen}>
                        <ReceiptPicture of={p.receipt!} className="h-12! w-9! shrink-0 rounded-md" />
                        <span className="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
                            <span><strong>Paid by {p.method}</strong>, {p.time} · {p.ref}</span>
                            {p.wrong?.map(([short]) => <Badge key={short} variant="outline" className={p.received ? '' : 'text-warning'}>Receipt {short.toLowerCase()}</Badge>)}
                        </span>
                        <ChevronRight className="shrink-0" />
                    </Button>
                </Row>
            </ul>
            <SectionHeading>As it is today</SectionHeading>
            <ul>
                <Row {...card}>
                    <p className="text-foreground">1 × Standard Wash, ₱140.00</p>
                    <p>Jun · Counter tablet</p>
                    <div className="mt-1 flex flex-col items-start gap-1">
                        <p className="text-foreground">Paid ₱140.00, GCash, 1:47 AM</p>
                        <p>Jun · Counter tablet</p>
                        <p>Paid 1:47 AM · arrived 1:52 AM</p>
                        <p>Reference 204615</p>
                        <p className="flex items-center gap-2"><Badge variant="outline">Receipt says ₱400.00</Badge><Button variant="outline" size="sm">Photo</Button></p>
                        <Button variant="outline" size="sm">Undo payment</Button>
                    </div>
                </Row>
            </ul>
        </>
    );
}
