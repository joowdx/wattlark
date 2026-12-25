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

/** None is a highlight (green, amber, sky) or a colour with a meaning on the site. */
export const COLOURS = {
    violet: {
        name: 'Violet',
        why: 'A white bird on strong violet. Far from all three highlights, and clear even in a browser tab.',
        ground: '#6d4aff',
        bird: '#ffffff',
    },
    lilac: {
        name: 'Lilac, white bolt',
        why: 'Softer, with a dark bird and the bolt lit up in white.',
        ground: '#a48bff',
        bird: '#160b3d',
        bolt: '#ffffff',
    },
    pink: {
        name: 'Pink, white bolt',
        why: 'The loudest. It leans towards the red that marks a problem on the site.',
        ground: '#f06bd0',
        bird: '#33082a',
        bolt: '#ffffff',
    },
    white: {
        name: 'Black and white',
        why: 'No colour at all, so it can never clash. Plainer, and easy to take for a shop’s own icon.',
        ground: '#ffffff',
        bird: '#111111',
    },
} satisfies Record<string, Colour>;

export type ColourKey = keyof typeof COLOURS;
