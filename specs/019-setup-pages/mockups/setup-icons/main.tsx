import { useState } from 'react';
import type { CSSProperties } from 'react';
import { createRoot } from 'react-dom/client';
import PageHeader from '@/components/PageHeader';
import Picture, { ground } from '@/components/Picture';
import SectionHeading from '@/components/SectionHeading';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import drawings from './pages.json';
import './app.css';

type Page = keyof typeof drawings;
type Piece = { d: string; fill?: string; stroke?: string; width?: number; opacity?: number; evenOdd?: boolean };

/** Each page's name, what it has now, what it is for, and the wash of colour behind its header. */
const PAGES: Record<Page, { title: string; now: string; about: string; tint: string }> = {
    machines: { title: 'Machines', now: '6 in use', about: 'The washers and dryers in your shop.', tint: '#14566b' },
    plugs: { title: 'Plugs', now: '6 plugs · 1 account', about: 'Smart plugs that tell when a machine runs.', tint: '#6b4f14' },
    prices: { title: 'Prices', now: '6 items · in PHP', about: 'What the counter sells, and for how much.', tint: '#4B2A86' },
    payments: { title: 'Payments', now: '3 ways to pay', about: 'How customers can pay.', tint: '#14604f' },
    attendants: { title: 'Attendants', now: '3 attendants · 1 with a shift open', about: 'The people who work at your counter.', tint: '#7a2447' },
    devices: { title: 'Devices', now: '2 devices · 1 online', about: 'Where attendants use the Wattlark app.', tint: '#38388f' },
    shop: { title: 'Shop', now: 'Liza’s Laundry · PHP', about: 'The shop’s name, time zone and currency.', tint: '#853b1e' },
};
const NAMES = Object.keys(PAGES) as Page[];

function PagePicture({ page, size }: { page: Page; size?: number }) {
    const { light, deep, pieces } = drawings[page];
    const shades: Record<string, string> = { light, deep, white: '#fff' };

    return (
        <div
            aria-hidden="true"
            style={{ ...ground({ light, deep }), width: size }}
            className={cn('relative aspect-square shrink-0 overflow-hidden rounded-md', size === undefined && 'w-full')}
        >
            <svg viewBox="0 0 100 100" className="absolute inset-0 size-full">
                {(pieces as Piece[]).map(({ d, fill, stroke, width, opacity, evenOdd }, i) => (
                    <path
                        key={i}
                        d={d}
                        fill={fill ? shades[fill] : 'none'}
                        stroke={stroke && shades[stroke]}
                        strokeWidth={width}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        opacity={opacity}
                        fillRule={evenOdd ? 'evenodd' : undefined}
                    />
                ))}
            </svg>
        </div>
    );
}

function App() {
    const [page, setPage] = useState<Page>('plugs');
    const { title, now, about, tint } = PAGES[page];

    return (
        <main className="mx-auto flex max-w-300 flex-col gap-8 p-2 pb-12 phone:p-0 phone:pb-8">
            <section
                data-frame
                style={{ '--tint': tint } as CSSProperties}
                className="relative isolate overflow-hidden rounded-[10px] bg-card p-6 phone:rounded-none phone:p-4"
            >
                <div className="pointer-events-none absolute inset-x-0 top-0 -z-10 h-105 bg-linear-to-b from-(--tint) to-card opacity-80" />
                <div className="flex flex-col gap-4">
                    <PageHeader label="Setup" title={title} picture={<PagePicture page={page} />}>
                        <p className="truncate">{now}</p>
                        <p data-about className="mt-1 truncate text-sm">
                            {about}
                        </p>
                    </PageHeader>
                    <nav aria-label="Setup" className="flex flex-wrap gap-2 phone:gap-1.5">
                        {NAMES.map((name) => (
                            <Button
                                key={name}
                                size="sm"
                                variant={name === page ? 'default' : 'secondary'}
                                aria-current={name === page ? 'page' : undefined}
                                onClick={() => setPage(name)}
                            >
                                {PAGES[name].title}
                            </Button>
                        ))}
                    </nav>
                </div>
            </section>

            <section className="flex flex-col gap-4 px-6 phone:px-4">
                <SectionHeading id="all">All seven</SectionHeading>
                <ul className="grid grid-cols-4 gap-5 phone:grid-cols-2">
                    {NAMES.map((name) => (
                        <li key={name} className="flex flex-col gap-2 font-semibold">
                            <PagePicture page={name} />
                            {PAGES[name].title}
                        </li>
                    ))}
                </ul>
            </section>

            <section className="flex flex-col gap-4 px-6 phone:px-4">
                <SectionHeading id="small" note="The second row is the icons you already have.">
                    Small
                </SectionHeading>
                <div className="flex flex-wrap gap-3">
                    {NAMES.map((name) => (
                        <PagePicture key={name} page={name} size={56} />
                    ))}
                </div>
                <div className="flex flex-wrap gap-3">
                    <Picture kind="washer" size={56} />
                    <Picture kind="dryer" size={56} />
                    <Picture kind="product" icon="detergent" colour={2} size={56} />
                    <Picture kind="product" icon="sachet" colour={0} size={56} />
                    <Picture kind="product" icon="stain" colour={1} size={56} />
                    <Picture kind="service" icon="shoe" colour={12} size={56} />
                    <Picture kind="service" icon="folded" colour={7} size={56} />
                </div>
            </section>
        </main>
    );
}

createRoot(document.getElementById('app')!).render(<App />);
