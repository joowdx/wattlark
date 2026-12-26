import { useState } from 'react';
import { createRoot } from 'react-dom/client';
import PageHeader from '@/components/PageHeader';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import Counter from './Counter';
import Prices from './Prices';
import Queue from './Queue';
import './app.css';

const PAGES = { Counter, Queue, Prices };
type Page = keyof typeof PAGES;

function Mockup() {
    const [page, setPage] = useState<Page>((document.body.dataset.page as Page) ?? 'Counter');
    const Shown = PAGES[page];

    return (
        <main className="mx-auto flex max-w-[90rem] flex-col gap-4 p-6 phone:p-3">
            <ToggleGroup type="single" variant="outline" aria-label="Page of the mock-up" value={page} onValueChange={(p) => p && setPage(p as Page)}>
                {Object.keys(PAGES).map((p) => (
                    <ToggleGroupItem key={p} value={p} className="h-11 px-4">
                        {p}
                    </ToggleGroupItem>
                ))}
            </ToggleGroup>
            <div>
                <PageHeader label={page} title={page} />
                <Shown />
            </div>
        </main>
    );
}

createRoot(document.getElementById('app')!).render(<Mockup />);
