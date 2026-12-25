import type { ComponentProps, ReactNode } from 'react';

type SvgProps = ComponentProps<'svg'>;

const WING = 'M25.53 22.52 18.99 41.2h10.9L24.71 56H2Z';
const BODY =
    'M28 19a13 13 0 0 1 24.6-6L63 19.5 54 24v8a24 24 0 0 1-22.51 23.95L38.91 34.8H28Z';
/** Runs a little under the wing and the body, so no ground shows at the seams. */
const BOLT =
    'M28 19 29 20V33.8H40.3L32.6 55.8 24.71 56H23.9L28.5 42.2H17.6L24.4 24.2 25.53 22.52Z';

/** The Split lark. Without a colour of its own the bolt is a gap, and the ground shows through. */
export function Lark({ bolt, ...props }: SvgProps & { bolt?: string }) {
    return (
        <svg
            viewBox="0 0 64 64"
            fill="currentColor"
            aria-hidden="true"
            {...props}
        >
            {bolt && <path d={BOLT} fill={bolt} />}
            <path d={WING} />
            <path d={BODY} />
        </svg>
    );
}

export type Colour = {
    name: string;
    why: ReactNode;
    ground: string;
    bird: string;
    bolt?: string;
};

export const COLOURS = {
    lit: {
        name: 'Green, white bolt',
        why: 'The site’s green with the bolt lit up, so it is the first thing you see even in a browser tab.',
        ground: '#4ade80',
        bird: '#04210f',
        bolt: '#ffffff',
    },
    green: {
        name: 'Green',
        why: 'Two colours only. Calm, but the bolt goes quiet when small.',
        ground: '#4ade80',
        bird: '#04210f',
    },
    night: {
        name: 'Night',
        why: 'A green bird on dark green. Quiet beside a shop’s own icon; faint on a dark browser tab.',
        ground: '#0a3a20',
        bird: '#4ade80',
    },
    yellow: {
        name: 'Yellow',
        why: 'The app’s icon colour today. On the site, this yellow also marks a warning.',
        ground: '#ffc247',
        bird: '#1a1200',
    },
} satisfies Record<string, Colour>;

export type ColourKey = keyof typeof COLOURS;
