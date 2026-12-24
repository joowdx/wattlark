import type { CSSProperties } from 'react';
import { cn } from '@/lib/utils';
import type { ItemKind, MachineStatus } from '@/types';

// The drawings that stand where Spotify has covers (011 contracts/web-ui.md "Pictures"). They
// only repeat what a word beside them says, so a screen reader is not told about them.

type Pair = readonly [light: string, dark: string];

const KINDS: Record<Exclude<ItemKind, 'product'>, Pair> = {
    washer: ['#3b8bff', '#0b2c70'],
    dryer: ['#ff7b42', '#7d2013'],
    service: ['#22c9a2', '#07514a'],
};

/** By the number the server keeps on each product, so its colour never changes. */
const PRODUCTS: readonly Pair[] = [
    ['#b45cff', '#3e1478'],
    ['#ff5c93', '#701240'],
    ['#7577ff', '#23207a'],
    ['#ffc247', '#6b4a08'],
    ['#a3d63a', '#3c5209'],
    ['#ff6464', '#7a1414'],
    ['#e86be8', '#63125f'],
    ['#5fd0f0', '#0e4f66'],
    ['#c9a27a', '#523619'],
    ['#5bc46b', '#14532b'],
    ['#b9c2d0', '#3a4252'],
    ['#dcd44a', '#57520a'],
];

/** A kind's two colours, for the card or chart that belongs to it. */
export function colours(kind: ItemKind, colour?: number | null): Pair {
    return kind === 'product'
        ? (PRODUCTS[colour ?? 0] ?? PRODUCTS[0])
        : KINDS[kind];
}

export type PictureProps = {
    kind: ItemKind;
    /** A product's number, 0 to 11. */
    colour?: number | null;
    running?: boolean;
    dimmed?: boolean;
    /** The machine alone, on whatever is behind it. */
    bare?: boolean;
    /** In px; without it the picture is as wide as what holds it. */
    size?: number;
    className?: string;
};

export default function Picture({
    kind,
    colour,
    running = false,
    dimmed = false,
    bare = false,
    size,
    className,
}: PictureProps) {
    const [light, dark] = colours(kind, colour);

    return (
        <div
            aria-hidden="true"
            data-picture={kind}
            data-dimmed={dimmed || undefined}
            style={{
                ...(!bare && {
                    backgroundImage: `radial-gradient(circle at 25% 15%, ${light}, ${dark})`,
                }),
                ...(size !== undefined && { width: size }),
            }}
            className={cn(
                'relative aspect-square shrink-0',
                !bare && 'overflow-hidden rounded-md',
                size === undefined && 'w-full',
                'data-dimmed:brightness-70 data-dimmed:saturate-35',
                className,
            )}
        >
            {bare && (
                <div className="absolute inset-[8%] rounded-full shadow-[0_12px_28px_rgba(0,0,0,.45)]" />
            )}
            {kind === 'washer' || kind === 'dryer' ? (
                <Machine kind={kind} running={running} />
            ) : (
                <svg viewBox="0 0 100 100" className="absolute inset-0">
                    {kind === 'service' ? (
                        <Stars />
                    ) : (
                        <Packet light={light} dark={dark} />
                    )}
                </svg>
            )}
        </div>
    );
}

/** A machine's picture as its status has it: only Running moves, only Offline is dimmed. */
export function MachinePicture({
    kind,
    status,
    ...rest
}: Omit<PictureProps, 'kind' | 'colour' | 'running' | 'dimmed'> & {
    kind: ItemKind;
    status: MachineStatus | null;
}) {
    return (
        <Picture
            kind={kind}
            running={status?.code === 'running'}
            dimmed={status?.code === 'offline'}
            {...rest}
        />
    );
}

function Machine({
    kind,
    running,
}: {
    kind: 'washer' | 'dryer';
    running: boolean;
}) {
    const [light, dark] = KINDS[kind];

    return (
        <>
            <svg viewBox="0 0 100 100" className="absolute inset-0">
                <circle cx="50" cy="50" r="42" fill="#fff" opacity=".25" />
                <circle cx="50" cy="50" r="36" fill="#fff" />
                <circle cx="50" cy="50" r="28" fill={dark} />
                {!running &&
                    (kind === 'washer' ? (
                        <StillWater light={light} />
                    ) : (
                        <StillHeat light={light} />
                    ))}
            </svg>
            {running && (
                <div
                    className="absolute overflow-hidden rounded-full"
                    style={WINDOW}
                >
                    {kind === 'washer' ? (
                        <Water light={light} />
                    ) : (
                        <Heat light={light} />
                    )}
                </div>
            )}
            <svg viewBox="0 0 100 100" className="absolute inset-0">
                <path
                    d="M29 42a23 23 0 0 1 12-13"
                    fill="none"
                    stroke="#fff"
                    strokeWidth="3"
                    strokeLinecap="round"
                    opacity=".8"
                />
            </svg>
        </>
    );
}

// What moves lies in the machine's window, 55 of the drawing's 100 units wide, and each layer
// is an <svg> of its own: a transform on it is a job for the compositor, while one inside an
// <svg> would draw the whole picture again on every frame (R7).

const WINDOW_FROM = 22.5;
const WINDOW_SIZE = 55;
const percent = (units: number) => `${(units / WINDOW_SIZE) * 100}%`;

const WINDOW: CSSProperties = {
    left: `${WINDOW_FROM}%`,
    top: `${WINDOW_FROM}%`,
    width: `${WINDOW_SIZE}%`,
    height: `${WINDOW_SIZE}%`,
};

/** Where a layer with this viewBox lies, so its units are the drawing's. */
function placed(x: number, y: number, w: number, h: number) {
    return {
        viewBox: `${x} ${y} ${w} ${h}`,
        style: {
            left: percent(x - WINDOW_FROM),
            top: percent(y - WINDOW_FROM),
            width: percent(w),
            height: percent(h),
        },
    };
}

const LAYER = 'absolute max-w-none will-change-transform';
const wave = (y: number, height: number) =>
    `M4 ${y}q9-${height} 18 0${'t18 0'.repeat(7)}V110H4Z`;

function Water({ light }: { light: string }) {
    return (
        <>
            <div className="absolute inset-0 animate-rock will-change-transform">
                <svg
                    {...placed(4, 0, 144, 110)}
                    data-moves="water"
                    className={cn(LAYER, 'animate-flow')}
                >
                    <path d={wave(51, 9)} fill={light} />
                </svg>
                <svg
                    {...placed(4, 0, 144, 110)}
                    data-moves="water"
                    className={cn(
                        LAYER,
                        'animate-flow [animation-direction:reverse] [animation-duration:3.1s]',
                    )}
                >
                    <path d={wave(59, 8)} fill="#fff" opacity=".35" />
                </svg>
            </div>
            <svg
                {...placed(22.5, 22.5, 55, 55)}
                data-moves="water"
                className={cn(
                    LAYER,
                    'animate-rock [animation-direction:alternate-reverse] [animation-duration:1.9s]',
                )}
            >
                <Bubbles />
            </svg>
        </>
    );
}

const HEAT = [
    { x: 38, className: '' },
    { x: 50, className: '[animation-duration:1.35s]' },
    { x: 62, className: '[animation-duration:2s]' },
];

const FADE =
    'linear-gradient(to bottom, transparent 8%, #000 36%, #000 68%, transparent 94%)';

function Heat({ light }: { light: string }) {
    return (
        <div className="absolute inset-0" style={{ maskImage: FADE }}>
            {HEAT.map(({ x, className }, i) => (
                <svg
                    key={x}
                    {...placed(x - 10, 0, 20, 130)}
                    data-moves="heat"
                    className={cn(LAYER, 'animate-rise', className)}
                >
                    <path
                        d={`M${x} 118${'q-7-7 0-14t0-14'.repeat(4)}`}
                        fill="none"
                        stroke={i === 1 ? '#ffe0a3' : light}
                        strokeWidth="5.5"
                        strokeLinecap="round"
                    />
                </svg>
            ))}
        </div>
    );
}

function Bubbles() {
    return (
        <g fill="#fff">
            <circle cx="42" cy="38" r="4" opacity=".8" />
            <circle cx="57" cy="34" r="2.6" opacity=".7" />
            <circle cx="60" cy="43" r="3" opacity=".5" />
        </g>
    );
}

function StillWater({ light }: { light: string }) {
    return (
        <>
            <path
                d="M23 52q9-8 18 0t18 0 18 0A27 27 0 0 1 23 52Z"
                fill={light}
            />
            <path
                d="M25 60q9-7 18 0t18 0 13 0A27 27 0 0 1 25 60Z"
                fill="#fff"
                opacity=".35"
            />
            <Bubbles />
        </>
    );
}

function StillHeat({ light }: { light: string }) {
    return (
        <g fill="none" strokeWidth="5.5" strokeLinecap="round">
            {HEAT.map(({ x }, i) => (
                <path
                    key={x}
                    d={`M${x} 66c-8-8 7-13 0-${i === 1 ? 34 : 28}`}
                    stroke={i === 1 ? '#ffe0a3' : light}
                />
            ))}
        </g>
    );
}

function star(x: number, y: number, r: number): string {
    const near = r * 0.14;

    return (
        `M${x} ${y - r}Q${x + near} ${y - near} ${x + r} ${y}` +
        `Q${x + near} ${y + near} ${x} ${y + r}` +
        `Q${x - near} ${y + near} ${x - r} ${y}` +
        `Q${x - near} ${y - near} ${x} ${y - r}Z`
    );
}

function Stars() {
    return (
        <g fill="#fff">
            <path d={star(45, 55, 34)} opacity=".96" />
            <path d={star(78, 24, 14)} opacity=".8" />
            <path d={star(80, 76, 9)} opacity=".6" />
        </g>
    );
}

const PACKET =
    'M28 16' +
    Array.from(
        { length: 9 },
        (_, j) => `L${28 + 5.5 * j} ${16 + (j % 2 ? -4 : 0)}`,
    ).join('') +
    'L72 84' +
    Array.from(
        { length: 9 },
        (_, j) => `L${72 - 5.5 * j} ${84 + (j % 2 ? 4 : 0)}`,
    ).join('') +
    'Z';

function Packet({ light, dark }: { light: string; dark: string }) {
    return (
        <g transform="rotate(-10 50 50)">
            <path d={PACKET} fill="#fff" opacity=".95" />
            <path d="M28 30H72V70H28Z" fill={light} />
            <circle cx="50" cy="50" r="13" fill="#fff" />
            <path
                d="M50 40c5 7 8 10 8 14a8 8 0 0 1-16 0c0-4 3-7 8-14Z"
                fill={dark}
            />
            <path
                d="M28 23H72M28 77H72"
                stroke={light}
                strokeWidth="1.5"
                opacity=".6"
            />
            <path d="M60 16h7v68h-7z" fill="#fff" opacity=".22" />
        </g>
    );
}
