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
import { StrictMode, useState } from 'react';
import type { ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { cn } from '@/lib/utils';
import { MARKS, Today } from './marks';
import type { MarkKey, Shape } from './marks';

const GREEN = 'bg-primary text-primary-foreground';

/** The mark on its ground, as the site draws it. */
function Tile({
    Shape,
    className,
    size = 'size-[64%]',
}: {
    Shape: Shape;
    className: string;
    size?: string;
}) {
    return (
        <span
            className={cn('grid shrink-0 place-items-center', GREEN, className)}
        >
            <Shape className={size} />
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

function SidePanel({ Shape }: { Shape: Shape }) {
    return (
        <div className="flex w-full max-w-65 flex-col rounded-[10px] bg-card">
            <p className="flex items-center gap-3 p-4 pb-3 text-[1.0625rem] font-bold tracking-[-.02em]">
                <Tile Shape={Shape} className="size-9 rounded-lg" />
                Fresh Bubbles
            </p>
            {NAV.map(([Icon, name]) => (
                <p
                    key={name}
                    className="flex min-h-10 items-center gap-3 px-4.5 font-semibold text-muted-foreground"
                >
                    <Icon className="size-5" aria-hidden />
                    {name}
                </p>
            ))}
            <p className="mt-6 flex items-center gap-2 px-4.5 py-3 text-sm font-semibold text-muted-foreground">
                <Tile Shape={Shape} className="size-6 rounded-full" />
                Wattlark
            </p>
        </div>
    );
}

function BrowserTab({ Shape, light }: { Shape: Shape; light?: boolean }) {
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
                    Shape={Shape}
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
function HomeScreen({ Shape }: { Shape: Shape }) {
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
                <Tile Shape={Shape} className={app} size="size-[58%]" />
                Wattlark
            </p>
            <p className="col-start-3 flex flex-col items-center gap-1.5">
                <Tile
                    Shape={Shape}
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
                    <Shape className="size-[58%]" />
                </span>
                Themed
            </p>
        </div>
    );
}

function Page() {
    const [picked, setPicked] = useState<MarkKey>('bolt');
    const { Shape, name } = MARKS[picked];

    return (
        <main className="mx-auto flex max-w-300 flex-col gap-12 px-6 py-10 phone:gap-9 phone:px-4 phone:py-6">
            <header className="flex flex-wrap items-end justify-between gap-x-12 gap-y-6">
                <div className="max-w-140">
                    <h1 className="text-4xl font-bold tracking-[-.04em] text-balance">
                        Wattlark’s new icon
                    </h1>
                    <p className="mt-3 text-muted-foreground">
                        Four birds, because a lark is in the name. Press one to
                        see it where Wattlark is used.
                    </p>
                </div>
                <Place title="Today: three places, three answers">
                    <div className="flex items-center gap-5 text-sm">
                        <span className="flex items-center gap-2">
                            <Tile
                                Shape={Today}
                                className="size-9 rounded-lg"
                                size="size-5"
                            />
                            Site
                        </span>
                        <span className="flex items-center gap-2">
                            <span className="grid size-9 place-items-center rounded-full border border-border bg-[#121212] text-[#ffc247]">
                                <svg
                                    viewBox="30 24 46 60"
                                    className="size-6"
                                    fill="currentColor"
                                    aria-hidden="true"
                                >
                                    <path d="M58,30L40,58h12l-4,20 18,-28H54z" />
                                </svg>
                            </span>
                            App
                        </span>
                        <span className="flex items-center gap-2">
                            <span className="size-9 rounded-lg border border-dashed border-field-border" />
                            Browser tab: none
                        </span>
                    </div>
                </Place>
            </header>

            <ToggleGroup
                type="single"
                spacing={3}
                aria-label="Icon"
                value={picked}
                onValueChange={(key) => key && setPicked(key as MarkKey)}
                className="grid w-full grid-cols-4 items-stretch gap-4 phone:grid-cols-1 tablet:grid-cols-2"
            >
                {(Object.keys(MARKS) as MarkKey[]).map((key) => {
                    const mark = MARKS[key];

                    return (
                        <ToggleGroupItem
                            key={key}
                            value={key}
                            className="flex h-auto w-full shrink flex-col items-start justify-start gap-4 rounded-xl bg-card p-5 text-left font-normal whitespace-normal hover:bg-secondary hover:text-foreground data-[state=on]:bg-secondary data-[state=on]:text-foreground data-[state=on]:ring-2 data-[state=on]:ring-primary [&_svg:not([class*='size-'])]:size-auto"
                        >
                            <Tile
                                Shape={mark.Shape}
                                className="aspect-square w-full max-w-60 rounded-[22%]"
                            />
                            <span className="flex h-9 items-center gap-3">
                                <Tile
                                    Shape={mark.Shape}
                                    className="size-9 rounded-lg"
                                />
                                <Tile
                                    Shape={mark.Shape}
                                    className="size-6 rounded-full"
                                />
                                <Tile
                                    Shape={mark.Shape}
                                    className="size-4 rounded-[4px]"
                                    size="size-[82%]"
                                />
                                <mark.Shape className="size-6 text-primary" />
                            </span>
                            <span>
                                <span className="block text-lg font-bold">
                                    {mark.name}
                                </span>
                                <span className="mt-1 block text-sm text-muted-foreground">
                                    {mark.why}
                                </span>
                            </span>
                        </ToggleGroupItem>
                    );
                })}
            </ToggleGroup>

            <section
                aria-label={`${name} in place`}
                className="grid grid-cols-[auto_1fr_auto] gap-x-12 gap-y-10 phone:grid-cols-1 tablet:grid-cols-2"
            >
                <Place title="Side panel: beside the shop with no icon, and at the foot">
                    <SidePanel Shape={Shape} />
                </Place>
                <div className="flex flex-col gap-10">
                    <Place title="Browser tab, dark and light">
                        <div className="flex flex-col gap-3">
                            <BrowserTab Shape={Shape} />
                            <BrowserTab Shape={Shape} light />
                        </div>
                    </Place>
                    <Place title="One colour, on white and on black">
                        <div className="flex gap-3">
                            <span className="flex flex-1 items-center justify-center gap-3 rounded-xl bg-white py-6 text-2xl font-bold tracking-[-.04em] text-black">
                                <Shape className="size-11" />
                                Wattlark
                            </span>
                            <span className="flex flex-1 items-center justify-center gap-3 rounded-xl border border-border bg-black py-6 text-2xl font-bold tracking-[-.04em]">
                                <Shape className="size-11 text-primary" />
                                Wattlark
                            </span>
                        </div>
                    </Place>
                </div>
                <Place title="Attendant app, on the device’s home screen">
                    <HomeScreen Shape={Shape} />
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
