import { useState } from 'react';
import { createRoot } from 'react-dom/client';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import Counter from './Counter';
import { START } from './data';
import type { Thing } from './data';
import Prices, { FORMS } from './Prices';
import Stock from './Stock';
import Totals from './Totals';
import './app.css';

const PAGES = { Prices, Stock, Totals, Counter };
type Page = keyof typeof PAGES;
const PICK = 'min-h-11 px-4 data-[state=on]:text-primary data-[state=on]:inset-ring-2 data-[state=on]:inset-ring-primary phone:px-3';

/** What the address names: a page, and the form that is open over Prices. */
const [startPage, startForm] = decodeURIComponent(location.hash.slice(1)).split('/');

function Mockup() {
    const [page, setPage] = useState<Page>(startPage in PAGES ? (startPage as Page) : 'Prices');
    const [form, setForm] = useState<string | undefined>(startForm);
    const [things, setThings] = useState<Thing[]>(START);
    const Shown = PAGES[page];
    const go = (to: Page, open?: string) => {
        setPage(to);
        setForm(open);
        history.replaceState(null, '', `#${to}${open ? `/${open}` : ''}`);
    };

    return (
        <main className="mx-auto flex max-w-[90rem] flex-col gap-6 p-6 phone:gap-5 phone:p-3.5">
            <div role="group" aria-label="The drawing" className="flex flex-col gap-3 rounded-lg border border-dashed border-field-border p-3.5">
                <p className="text-sm text-muted-foreground">Drawing of spec 025. This box is not part of the site.</p>
                <ToggleGroup type="single" variant="outline" aria-label="Page" value={page} onValueChange={(p) => p && go(p as Page)} className="flex-wrap">
                    {Object.keys(PAGES).map((p) => (
                        <ToggleGroupItem key={p} value={p} className={PICK}>
                            {p}
                        </ToggleGroupItem>
                    ))}
                </ToggleGroup>
                {page === 'Prices' && (
                    <ToggleGroup type="single" variant="outline" spacing={2} aria-label="Open the form" value={form ?? ''} onValueChange={(f) => go('Prices', f || undefined)} className="flex-wrap">
                        {Object.entries(FORMS).map(([key, { label }]) => (
                            <ToggleGroupItem key={key} value={key} className={PICK}>
                                {label}
                            </ToggleGroupItem>
                        ))}
                    </ToggleGroup>
                )}
            </div>
            <Shown things={things} onThings={setThings} form={form} onForm={(f?: string) => go(page, f)} />
        </main>
    );
}

createRoot(document.getElementById('app')!).render(<Mockup />);
