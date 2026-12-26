import { useState } from 'react';
import { createRoot } from 'react-dom/client';
import SalesPicture from '@/components/SalesPicture';
import StillPicture from '@/components/StillPicture';
import TabbedHeader from '@/components/TabbedHeader';
import Tabs from '@/components/Tabs';
import { TooltipProvider } from '@/components/ui/tooltip';
import { PAYMENTS } from './data';
import Payments, { needsLook } from './Payments';
import PaymentSheet from './PaymentSheet';
import SaleCards from './SaleCards';
import './app.css';

const TABS = ['Shifts', 'Payments', 'Voids', 'Items', 'Stock', 'Machines', 'Counter'];
const PICTURE = {
    light: '#b9d93f', deep: '#3f4d0a',
    pieces: [
        { d: 'M28 14L82 14A7 7 0 0 1 89 21L89 47A7 7 0 0 1 82 54L28 54A7 7 0 0 1 21 47L21 21A7 7 0 0 1 28 14Z', fill: 'white', opacity: 0.55 },
        { d: 'M18 30L74 30A7 7 0 0 1 81 37L81 69A7 7 0 0 1 74 76L18 76A7 7 0 0 1 11 69L11 37A7 7 0 0 1 18 30Z', fill: 'white', opacity: 0.97 },
        { d: 'M35 53A11 11 0 1 0 57 53A11 11 0 1 0 35 53Z', fill: 'light', opacity: 1 },
        { d: 'M20 40L26 40M66 66L72 66', stroke: 'deep', width: 4.6, opacity: 1 },
        { d: 'M53 72A18 18 0 1 0 89 72A18 18 0 1 0 53 72Z', fill: 'deep', opacity: 1 },
        { d: 'M62.5 72.5L69 79L80 66', stroke: 'white', width: 5.2, opacity: 1 },
    ],
} as never;

function App() {
    const [payments, setPayments] = useState(PAYMENTS);
    const [page, setPage] = useState('Payments');
    const [open, setOpen] = useState<{ id: string; among: string[] }>();
    const tick = (id: string, on: boolean) => setPayments(payments.map((p) => (p.id === id ? { ...p, received: on ? 'Liza, Dec 27, 10:40 AM' : undefined } : p)));
    const at = open ? open.among.indexOf(open.id) : -1;
    const isPayments = page === 'Payments';

    return (
        <TooltipProvider>
            <main className="p-2 phone:p-0">
                <div className="relative isolate mx-auto flex max-w-[88rem] flex-col gap-4 overflow-hidden rounded-[10px] bg-card p-6 pb-10 phone:rounded-none phone:p-4">
                    <div aria-hidden="true" style={{ background: `linear-gradient(${isPayments ? '#4A5A10' : '#4B2A86'}, transparent)` }} className="absolute inset-x-0 top-0 -z-10 h-105 opacity-80" />
                    <div
                        className="contents"
                        onClickCapture={(e) => {
                            const label = TABS.find((t) => (e.target as Element).closest('a')?.textContent?.startsWith(t));

                            if (label) {
                                e.preventDefault();
                                e.stopPropagation();
                            }

                            if (label === 'Payments' || label === 'Shifts') {
                                setPage(label);
                            }
                        }}
                    >
                        <TabbedHeader
                            label="Sales"
                            title={page}
                            picture={isPayments ? <StillPicture of={PICTURE} /> : <SalesPicture page="shifts" />}
                            now={isPayments ? `${payments.filter(needsLook).length} need a look` : 'One sale of a shift, with a payment that opens'}
                            about={isPayments ? 'What came in, and what you have seen in your accounts.' : 'The rest of this page stays as it is.'}
                        >
                            <Tabs label="Sales" items={TABS.map((label) => ({ href: `#${label}`, label, current: label === page, ...(label === 'Payments' && { count: payments.filter(needsLook).length, countLabel: 'need a look' }) }))} />
                        </TabbedHeader>
                    </div>
                    {isPayments ? (
                        <Payments payments={payments} onOpen={(id, among) => setOpen({ id, among })} onTick={tick} />
                    ) : (
                        <SaleCards payment={payments.find((p) => p.id === 'e')!} onOpen={() => setOpen({ id: 'e', among: ['e'] })} />
                    )}
                </div>
            </main>
            {open && (
                <PaymentSheet
                    payment={payments.find((p) => p.id === open.id)!}
                    at={at}
                    of={open.among.length}
                    onStep={(by) => open.among[at + by] && setOpen({ ...open, id: open.among[at + by] })}
                    onTick={(on) => tick(open.id, on)}
                    onClose={() => setOpen(undefined)}
                />
            )}
        </TooltipProvider>
    );
}

createRoot(document.getElementById('app')!).render(<App />);
