import './app.css';
import {
    Activity,
    Clock,
    Plus,
    Server,
    Settings2,
    Shirt,
    Tag,
    X,
} from 'lucide-react';
import { StrictMode, useEffect, useState } from 'react';
import type { ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { HIGHLIGHTS } from '@/hooks/useHighlight';
import type { Highlight } from '@/hooks/useHighlight';
import { cn } from '@/lib/utils';
import { COLOURS, Lark } from './marks';
import type { Colour, ColourKey } from './marks';

/** The mark on its own ground, whatever highlight the owner picked for the site. */
function Tile({
    colour,
    className,
    size = 'size-[64%]',
}: {
    colour: Colour;
    className: string;
    size?: string;
}) {
    return (
        <span
            className={cn('grid shrink-0 place-items-center', className)}
            style={{ background: colour.ground, color: colour.bird }}
        >
            <Lark bolt={colour.bolt} className={size} />
        </span>
    );
}

function Place({
    title,
    className,
    children,
}: {
    title: string;
    className?: string;
    children: ReactNode;
}) {
    return (
        <figure className={cn('flex flex-col gap-3', className)}>
            <figcaption className="text-sm text-muted-foreground">
                {title}
            </figcaption>
            {children}
        </figure>
    );
}

const NAV = [
    [Tag, 'Sales'],
    [Shirt, 'Queue'],
    [Activity, 'Status'],
    [Clock, 'Events'],
    [Settings2, 'Setup'],
    [Server, 'System'],
] as const;

function SidePanel({ colour }: { colour: Colour }) {
    return (
        <div className="flex w-full max-w-65 flex-col rounded-[10px] bg-card">
            <p className="flex items-center gap-3 p-4 pb-3 text-[1.0625rem] font-bold tracking-[-.02em]">
                <Tile colour={colour} className="size-9 rounded-lg" />
                Fresh Bubbles
            </p>
            {NAV.map(([Icon, name]) => (
                <p
                    key={name}
                    className="flex min-h-10 items-center gap-3 px-4.5 font-semibold text-muted-foreground"
                >
                    <Icon className="size-5" aria-hidden />
                    {name}
                    {name === 'Queue' && (
                        <span className="ml-auto min-w-5.5 rounded-full bg-primary px-1.5 text-center text-sm font-bold text-primary-foreground">
                            3
                        </span>
                    )}
                </p>
            ))}
            <p className="mt-6 flex items-center gap-2 px-4.5 py-3 text-sm font-semibold text-muted-foreground">
                <Tile colour={colour} className="size-6 rounded-full" />
                Wattlark
            </p>
        </div>
    );
}

function BrowserTab({ colour, light }: { colour: Colour; light?: boolean }) {
    return (
        <div
            className={cn(
                'flex items-end gap-2 rounded-t-lg px-3 pt-2',
                light ? 'bg-[#dee1e6]' : 'bg-[#35363a]',
            )}
        >
            <p
                className={cn(
                    'flex h-9 w-56 items-center gap-2 rounded-t-lg px-3 text-xs',
                    light
                        ? 'bg-white text-neutral-800'
                        : 'bg-[#202124] text-neutral-100',
                )}
            >
                <Tile
                    colour={colour}
                    className="size-4 rounded-[4px]"
                    size="size-[82%]"
                />
                <span className="flex-1 truncate">Status · Fresh Bubbles</span>
                <X className="size-3.5" aria-hidden />
            </p>
            <Plus
                className={cn(
                    'mb-2.5 size-4',
                    light ? 'text-neutral-700' : 'text-neutral-300',
                )}
                aria-hidden
            />
        </div>
    );
}

/** The home screen cuts the app's icon to a shape of its own, and can recolour it. */
function HomeScreen({ colour }: { colour: Colour }) {
    const app = 'size-13 rounded-full';

    return (
        <div className="grid w-full max-w-80 grid-cols-4 justify-items-center gap-y-5 rounded-[28px] bg-linear-to-b from-[#27445c] to-[#0f1b2b] px-4 py-7 text-center text-xs text-white">
            {[
                ['Mail', 'bg-[#2f6bdb]'],
                ['Camera', 'bg-[#59616e]'],
                ['Clock', 'bg-[#e9edf4]'],
            ].map(([name, ground]) => (
                <p key={name} className="flex flex-col items-center gap-1.5">
                    <span className={cn(app, ground)} />
                    {name}
                </p>
            ))}
            <p className="flex flex-col items-center gap-1.5">
                <Tile colour={colour} className={app} size="size-[58%]" />
                Wattlark
            </p>
            <p className="col-start-3 flex flex-col items-center gap-1.5">
                <Tile
                    colour={colour}
                    className="size-13 rounded-[18px]"
                    size="size-[62%]"
                />
                Square
            </p>
            <p className="flex flex-col items-center gap-1.5">
                <span
                    className={cn(
                        app,
                        'grid place-items-center bg-[#c9ddf5] text-[#17324d]',
                    )}
                >
                    <Lark className="size-[58%]" />
                </span>
                Themed
            </p>
        </div>
    );
}

const HIGHLIGHT_NAMES: Record<Highlight, string> = {
    green: 'Green',
    amber: 'Amber',
    sky: 'Sky',
};

function Page() {
    const [picked, setPicked] = useState<ColourKey>('violet');
    const [highlight, setHighlight] = useState('green');
    const colour: Colour = COLOURS[picked];

    useEffect(() => {
        document.documentElement.dataset.accent = highlight;
    }, [highlight]);

    return (
        <main className="mx-auto flex max-w-300 flex-col gap-12 px-6 py-10 phone:gap-9 phone:px-4 phone:py-6">
            <header className="max-w-140">
                <h1 className="text-4xl font-bold tracking-[-.04em] text-balance">
                    The Split lark’s colour
                </h1>
                <p className="mt-3 text-muted-foreground">
                    Press a colour to see it where Wattlark is used.
                </p>
            </header>

            <ToggleGroup
                type="single"
                spacing={3}
                aria-label="Colour"
                value={picked}
                onValueChange={(key) => key && setPicked(key as ColourKey)}
                className="grid w-full grid-cols-4 items-stretch gap-4 phone:grid-cols-1 tablet:grid-cols-2"
            >
                {(Object.keys(COLOURS) as ColourKey[]).map((key) => {
                    const each: Colour = COLOURS[key];

                    return (
                        <ToggleGroupItem
                            key={key}
                            value={key}
                            className="flex h-auto w-full shrink flex-col items-start justify-start gap-4 rounded-xl bg-card p-5 text-left font-normal whitespace-normal hover:bg-secondary hover:text-foreground data-[state=on]:bg-secondary data-[state=on]:text-foreground data-[state=on]:ring-2 data-[state=on]:ring-foreground [&_svg:not([class*='size-'])]:size-auto"
                        >
                            <Tile
                                colour={each}
                                className="aspect-square w-full max-w-60 rounded-[22%]"
                            />
                            <span className="flex h-9 items-center gap-3">
                                <Tile
                                    colour={each}
                                    className="size-9 rounded-lg"
                                />
                                <Tile
                                    colour={each}
                                    className="size-6 rounded-full"
                                />
                                <Tile
                                    colour={each}
                                    className="size-4 rounded-[4px]"
                                    size="size-[82%]"
                                />
                            </span>
                            <span>
                                <span className="block text-lg font-bold">
                                    {each.name}
                                </span>
                                <span className="mt-1 block text-sm text-muted-foreground">
                                    {each.why}
                                </span>
                            </span>
                        </ToggleGroupItem>
                    );
                })}
            </ToggleGroup>

            <section
                aria-label={`${colour.name} in place`}
                className="grid grid-cols-[auto_1fr_auto] gap-x-12 gap-y-10 phone:grid-cols-1 tablet:grid-cols-2"
            >
                <Place title="Side panel, with the owner’s highlight">
                    <ToggleGroup
                        type="single"
                        variant="outline"
                        aria-label="Highlight"
                        value={highlight}
                        onValueChange={(key) => key && setHighlight(key)}
                    >
                        {HIGHLIGHTS.map((key) => (
                            <ToggleGroupItem
                                key={key}
                                value={key}
                                className="px-4 data-[state=on]:bg-foreground data-[state=on]:text-background"
                            >
                                {HIGHLIGHT_NAMES[key]}
                            </ToggleGroupItem>
                        ))}
                    </ToggleGroup>
                    <SidePanel colour={colour} />
                </Place>
                <div className="flex flex-col gap-10">
                    <Place title="Browser tab, dark and light">
                        <div className="flex flex-col gap-3">
                            <BrowserTab colour={colour} />
                            <BrowserTab colour={colour} light />
                        </div>
                    </Place>
                    <Place title="On white and on black">
                        <div className="flex gap-3">
                            {[
                                'bg-white text-black',
                                'border border-border bg-black',
                            ].map((ground) => (
                                <span
                                    key={ground}
                                    className={cn(
                                        'flex flex-1 items-center justify-center gap-3 rounded-xl py-6 text-2xl font-bold tracking-[-.04em]',
                                        ground,
                                    )}
                                >
                                    <Tile
                                        colour={colour}
                                        className="size-11 rounded-[22%]"
                                    />
                                    Wattlark
                                </span>
                            ))}
                        </div>
                    </Place>
                </div>
                <Place title="Attendant app, on the device’s home screen">
                    <HomeScreen colour={colour} />
                </Place>
            </section>
        </main>
    );
}

createRoot(document.getElementById('app')!).render(
    <StrictMode>
        <Page />
    </StrictMode>,
);
