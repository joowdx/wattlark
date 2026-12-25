import type { ReactNode } from 'react';
import { useState } from 'react';
import { createRoot } from 'react-dom/client';
import Mosaic, { ONE_OF_EACH } from '@/components/Mosaic';
import PageHeader from '@/components/PageHeader';
import SalesPicture from '@/components/SalesPicture';
import SectionHeading from '@/components/SectionHeading';
import StillPicture from '@/components/StillPicture';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { OPTIONS } from './options';
import type { Page } from './options';
import './app.css';

type Which = 'now' | 'a' | 'b';

const PAGES = Object.keys(OPTIONS) as Page[];
const LETTER = { a: 'A', b: 'B' };
const NOW: Record<Page, ReactNode> = {
    shifts: <Mosaic of={ONE_OF_EACH} />,
    voids: <SalesPicture page="voids" />,
    held: <SalesPicture page="held" />,
    items: <Mosaic of={ONE_OF_EACH} />,
    stock: (
        <Mosaic
            of={[
                { kind: 'product' },
                { kind: 'product', icon: 'detergent', colour: 2 },
            ]}
        />
    ),
    machines: <Mosaic of={[{ kind: 'washer' }, { kind: 'dryer' }]} />,
    counter: <SalesPicture page="counter" />,
};

function Icon({ page, which }: { page: Page; which: Which }) {
    if (which === 'now') {
        return NOW[page];
    }

    const { shades, [which]: option } = OPTIONS[page];

    return <StillPicture of={{ ...shades, pieces: option.pieces }} />;
}

function ShiftBar({ children }: { children: ReactNode }) {
    return (
        <div className="flex min-w-60 items-center gap-3 rounded-md bg-black p-3">
            <span className="w-13 shrink-0">{children}</span>
            <span>
                <span className="block font-semibold">attendant1's shift</span>
                <span className="block text-sm text-muted-foreground">
                    Open since 3:26 PM
                </span>
            </span>
        </div>
    );
}

function App() {
    const [page, setPage] = useState<Page>('shifts');
    const [which, setWhich] = useState<Which>('a');
    const { title, tint } = OPTIONS[page];

    return (
        <main className="mx-auto flex max-w-300 flex-col gap-10 p-2 pb-12 phone:p-0 phone:pb-8">
            <section className="relative isolate overflow-hidden rounded-[10px] bg-card p-6 phone:rounded-none phone:p-4">
                <div
                    style={{
                        background: `linear-gradient(${tint}, transparent)`,
                    }}
                    className="pointer-events-none absolute inset-x-0 top-0 -z-10 h-105 opacity-80"
                />
                <div className="flex flex-col gap-4">
                    <PageHeader
                        label="Sales"
                        title={title}
                        picture={<Icon page={page} which={which} />}
                    >
                        <p>
                            {which === 'now'
                                ? 'The icon it has now'
                                : OPTIONS[page][which].name}
                        </p>
                    </PageHeader>
                    <nav aria-label="Sales" className="flex flex-wrap gap-2">
                        {PAGES.map((name) => (
                            <Button
                                key={name}
                                size="sm"
                                variant={
                                    name === page ? 'default' : 'secondary'
                                }
                                aria-current={
                                    name === page ? 'page' : undefined
                                }
                                onClick={() => setPage(name)}
                            >
                                {OPTIONS[name].title}
                            </Button>
                        ))}
                    </nav>
                    <ToggleGroup
                        type="single"
                        value={which}
                        onValueChange={(value) =>
                            value && setWhich(value as Which)
                        }
                        aria-label="Icon"
                    >
                        <ToggleGroupItem value="now">Now</ToggleGroupItem>
                        <ToggleGroupItem value="a">A</ToggleGroupItem>
                        <ToggleGroupItem value="b">B</ToggleGroupItem>
                    </ToggleGroup>
                </div>
            </section>

            <section className="flex flex-col gap-4 px-6 phone:px-4">
                <SectionHeading id="each">
                    Pick A or B for each tab
                </SectionHeading>
                <ul className="flex flex-col gap-8">
                    {PAGES.map((name) => (
                        <li
                            key={name}
                            data-page={name}
                            className="flex flex-col gap-3"
                        >
                            <h3 className="text-lg font-bold">
                                {OPTIONS[name].title}
                            </h3>
                            <div className="grid max-w-170 grid-cols-3 gap-5 phone:gap-3">
                                {(['now', 'a', 'b'] as const).map((each) => (
                                    <figure
                                        key={each}
                                        className="flex flex-col gap-2"
                                    >
                                        <Icon page={name} which={each} />
                                        <figcaption className="text-sm">
                                            <strong className="block text-base">
                                                {each === 'now'
                                                    ? 'Now'
                                                    : LETTER[each]}
                                            </strong>
                                            {each !== 'now' && (
                                                <span className="text-muted-foreground">
                                                    {OPTIONS[name][each].name}
                                                </span>
                                            )}
                                        </figcaption>
                                    </figure>
                                ))}
                            </div>
                        </li>
                    ))}
                </ul>
            </section>

            <section className="flex flex-col gap-4 px-6 phone:px-4">
                <SectionHeading
                    id="bar"
                    note="The bar at the bottom of every page, at its real size."
                >
                    The open shift
                </SectionHeading>
                <div className="flex flex-wrap gap-4">
                    {(['now', 'a', 'b'] as const).map((each) => (
                        <div key={each} className="flex flex-col gap-2">
                            <ShiftBar>
                                <Icon page="shifts" which={each} />
                            </ShiftBar>
                            <strong>
                                {each === 'now'
                                    ? 'Now'
                                    : `Shifts ${LETTER[each]}`}
                            </strong>
                        </div>
                    ))}
                </div>
            </section>

            <section className="flex flex-col gap-4 px-6 phone:px-4">
                <SectionHeading id="small">Side by side, small</SectionHeading>
                {(['a', 'b'] as const).map((each) => (
                    <div
                        key={each}
                        className="flex flex-wrap items-center gap-3"
                    >
                        <strong className="w-5">{LETTER[each]}</strong>
                        {PAGES.map((name) => (
                            <span key={name} className="w-14">
                                <Icon page={name} which={each} />
                            </span>
                        ))}
                    </div>
                ))}
            </section>
        </main>
    );
}

createRoot(document.getElementById('app')!).render(<App />);
