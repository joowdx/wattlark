import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import PageHeader from '@/components/PageHeader';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import Counter from './Counter';
import Prices from './Prices';
import Product from './Product';
import Sales from './Sales';
import Stock from './Stock';
import { ThingPicture, thing } from './data';
import './app.css';

const PAGES = { Prices, Counter, Stock, Product, Sales };
type Page = keyof typeof PAGES;
const opened = () => {
    const [page, id] = decodeURIComponent(location.hash.slice(1)).split('/');

    return { page: page in PAGES ? (page as Page) : 'Prices', id };
};

function Mockup() {
    const [{ page, id }, setOpened] = useState(opened);
    useEffect(() => {
        const read = () => setOpened(opened());
        addEventListener('hashchange', read);

        return () => removeEventListener('hashchange', read);
    }, []);
    const Shown = PAGES[page];
    const product = page === 'Product' ? thing(id || 'ariel') : undefined;

    return (
        <main className="mx-auto flex max-w-[90rem] flex-col gap-4 p-6 phone:p-3">
            <ToggleGroup
                type="single"
                variant="outline"
                aria-label="Page of the mock-up"
                value={page}
                onValueChange={(p) => p && (location.hash = p)}
                className="flex-wrap"
            >
                {Object.keys(PAGES).map((p) => (
                    <ToggleGroupItem
                        key={p}
                        value={p}
                        className="h-11 px-4 phone:px-2.5"
                    >
                        {p}
                    </ToggleGroupItem>
                ))}
            </ToggleGroup>
            <PageHeader
                label={product ? 'Stock' : page}
                title={product?.name ?? page}
                picture={product && <ThingPicture of={product} />}
            />
            <Shown key={`${page}/${id}`} id={id} />
        </main>
    );
}

createRoot(document.getElementById('app')!).render(<Mockup />);
