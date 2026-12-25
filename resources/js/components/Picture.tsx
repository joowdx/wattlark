import type { CSSProperties } from 'react';
import { ItemDrawing, itemShades } from '@/components/ItemPicture';
import type { Shades } from '@/components/ItemPicture';
import { cn } from '@/lib/utils';
import type { ItemKind, MachineStatus } from '@/types';

// The drawings that stand where Spotify has covers (011 contracts/web-ui.md "Pictures"). They
// only repeat what a word beside them says, so a screen reader is not told about them.

export type MachineKind = Extract<ItemKind, 'washer' | 'dryer'>;

const KINDS: Record<MachineKind, Shades> = {
    washer: { light: '#3b8bff', deep: '#0b2c70' },
    dryer: { light: '#ff7b42', deep: '#7d2013' },
};

/** A machine's own colour, for the chart or the text that belongs to it. */
export function machineColour(kind: MachineKind): string {
    return KINDS[kind].light;
}

/** What a picture is drawn on. */
export function ground({ light, deep }: Shades): CSSProperties {
    return {
        backgroundImage: `radial-gradient(circle at 25% 15%, ${light}, ${deep})`,
    };
}

/** A machine's own ground, for one drawn `bare` on it. */
export function machineGround(kind: MachineKind): CSSProperties {
    return ground(KINDS[kind]);
}

export type PictureProps = {
    kind: ItemKind;
    /** A service's or product's own; without them it has the plain picture of its kind. */
    icon?: string | null;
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
    icon,
    colour,
    running = false,
    dimmed = false,
    bare = false,
    size,
    className,
}: PictureProps) {
    const machine = kind === 'washer' || kind === 'dryer';
    const shades = machine ? KINDS[kind] : itemShades(kind, colour);

    return (
        <div
            aria-hidden="true"
            data-picture={kind}
            data-dimmed={dimmed || undefined}
            style={{
                ...(!bare && ground(shades)),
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
            {machine ? (
                <Machine kind={kind} running={running} />
            ) : (
                <ItemDrawing kind={kind} icon={icon} colour={colour} />
            )}
        </div>
    );
}

/** A machine's picture as its status has it: only Running moves, only Offline is dimmed. */
export function MachinePicture({
    kind,
    status,
    ...rest
}: Omit<PictureProps, 'kind' | 'icon' | 'colour' | 'running' | 'dimmed'> & {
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

function Machine({ kind, running }: { kind: MachineKind; running: boolean }) {
    const { light, deep } = KINDS[kind];

    return (
        <>
            <svg viewBox="0 0 100 100" className="absolute inset-0 size-full">
                <circle cx="50" cy="50" r="42" fill="#fff" opacity=".25" />
                <circle cx="50" cy="50" r="36" fill="#fff" />
                <circle cx="50" cy="50" r="28" fill={deep} />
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
            <svg viewBox="0 0 100 100" className="absolute inset-0 size-full">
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
