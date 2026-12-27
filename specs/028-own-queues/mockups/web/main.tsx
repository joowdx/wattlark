import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import PageHeader from '@/components/PageHeader';
import SetupPicture from '@/components/SetupPicture';
import StillPicture from '@/components/StillPicture';
import TabbedHeader from '@/components/TabbedHeader';
import Tabs from '@/components/Tabs';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { TooltipProvider } from '@/components/ui/tooltip';
import Prices from './Prices';
import QueuePage from './QueuePage';
import Queues from './Queues';
import { Note } from './parts';
import { SHOP } from './shop';
import './app.css';

const PAGES = ['Queues', 'Prices', 'Queue'];
const SETUP = ['Machines', 'Meters', 'Prices', 'Queues', 'Payments', 'Attendants', 'Devices', 'Shop'];
const TINT: Record<string, string> = { Queues: '#5a3a14', Prices: '#4B2A86', Queue: '#3D2F7A' };
/** Three lanes, each further along than the one above. */
const PICTURE = {
    light: '#ffb347', deep: '#6b3a06',
    pieces: [24, 50, 76].flatMap((y, i) => [
        { d: `M20 ${y}L80 ${y}`, stroke: 'white', width: 13, opacity: 0.35 },
        { d: `M20 ${y}L${38 + i * 21} ${y}`, stroke: 'white', width: 13, opacity: 0.96 },
        { d: `M${34 + i * 21} ${y}A4 4 0 1 0 ${42 + i * 21} ${y}A4 4 0 1 0 ${34 + i * 21} ${y}Z`, fill: 'deep', opacity: 1 },
    ]),
} as never;
const here = () => decodeURIComponent(location.hash.slice(1)) || 'Queues';

function App() {
    const [shop, setShop] = useState(SHOP);
    const [hash, setHash] = useState(here);
    const [page, queue] = hash.split('/');
    const go = (to: string) => { location.hash = to; };
    useEffect(() => {
        const read = () => setHash(here());
        addEventListener('hashchange', read);

        return () => removeEventListener('hashchange', read);
    }, []);
    const change = { shop, onChange: setShop };

    return (
        <TooltipProvider>
            <main id="main" tabIndex={-1} className="p-2 outline-none phone:p-0">
                <div className="mx-auto flex max-w-[88rem] flex-wrap items-center gap-3 px-1 pb-2 phone:p-3">
                    <ToggleGroup type="single" aria-label="Page of the mock-up" value={page} onValueChange={(to) => to && go(to)}>
                        {PAGES.map((p) => <ToggleGroupItem key={p} value={p}>{p}</ToggleGroupItem>)}
                    </ToggleGroup>
                    <Note>the queues, services and orders are examples. What you change here also changes on the other pages.</Note>
                </div>
                <div className="relative isolate mx-auto flex max-w-[88rem] flex-col gap-4 overflow-hidden rounded-[10px] bg-card p-6 pb-10 phone:rounded-none phone:p-4">
                    <div aria-hidden="true" style={{ background: `linear-gradient(${TINT[page]}, transparent)` }} className="absolute inset-x-0 top-0 -z-10 h-105 opacity-80" />
                    {page === 'Queue' ? (
                        <PageHeader label="The shop" title="Queue">{shop.orders.filter((o) => o.things.some((t) => !t.release)).length} orders not released</PageHeader>
                    ) : (
                        <div
                            className="contents"
                            onClickCapture={(e) => {
                                const link = (e.target as Element).closest('a');

                                if (link) {
                                    e.preventDefault();
                                    e.stopPropagation();
                                    const to = PAGES.find((p) => p === link.textContent);

                                    if (to) {
                                        go(to);
                                    }
                                }
                            }}
                        >
                            <TabbedHeader
                                label="Setup"
                                title={page}
                                picture={page === 'Queues' ? <StillPicture of={PICTURE} /> : <SetupPicture page="items" />}
                                now={page === 'Queues' ? `${shop.queues.length + 1} queues` : `${shop.items.length} items · in PHP`}
                                about={page === 'Queues' ? 'Where the work of an order waits, and its steps.' : 'What the counter sells, and for how much.'}
                            >
                                <Tabs label="Setup" items={SETUP.map((label) => ({ href: `#${label}`, label, current: label === page }))} />
                            </TabbedHeader>
                        </div>
                    )}
                    {page === 'Queues' && <Queues {...change} onGo={go} />}
                    {page === 'Prices' && <Prices {...change} />}
                    {page === 'Queue' && <QueuePage key={queue} {...change} start={queue} />}
                </div>
            </main>
        </TooltipProvider>
    );
}

createRoot(document.getElementById('app')!).render(<App />);
