import type { ComponentProps, ReactNode } from 'react';
import AppLogoIcon from '@/components/AppLogoIcon';

type Shape = (props: ComponentProps<'svg'>) => ReactNode;

/** One colour, 64 units a side: the eye and the gaps are holes, so any ground shows through. */
const drawn = (shape: ReactNode): Shape =>
    function Drawn(props) {
        return (
            <svg
                viewBox="0 0 64 64"
                fill="currentColor"
                fillRule="evenodd"
                aria-hidden="true"
                {...props}
            >
                {shape}
            </svg>
        );
    };

export const Today: Shape = (props) => (
    <AppLogoIcon className={props.className} />
);

export const MARKS = {
    bolt: {
        name: 'Bolt lark',
        why: 'Today’s bolt, grown into a bird on the wing: watt and lark in one shape.',
        Shape: drawn(
            <path d="M6 37 39.72 8.48A10.5 10.5 0 0 1 55.2 10.63L62.5 15 56.9 17.96A10.5 10.5 0 0 1 52.87 24.85L43.5 32H56L4 60 21.5 37ZM48.5 12.2a2.8 2.8 0 1 0 0 5.6 2.8 2.8 0 0 0 0-5.6Z" />,
        ),
    },
    split: {
        name: 'Split lark',
        why: 'A sitting lark. The gap between its wing and its breast is the bolt.',
        Shape: drawn(
            <>
                <path d="M28 19a13 13 0 0 1 24.6-6L63 19.5 54 24v8a24 24 0 0 1-22.51 23.95L38.91 34.8H28Z" />
                <path d="M25.53 22.52 18.99 41.2h10.9L24.71 56H2Z" />
            </>,
        ),
    },
    plug: {
        name: 'Plug lark',
        why: 'A lark that stands on the two pins of a plug, which is where Wattlark listens.',
        Shape: drawn(
            <path d="M31 4a17 17 0 0 1 16.7 13.8L60 22.5l-12 5V35a6 6 0 0 1-6 6v19.5h-7.5V41H28v19.5h-7.5V41a12 12 0 0 1-11-8.5L4 17l10 3.5A17 17 0 0 1 31 4Zm7 11.8a3.4 3.4 0 1 0 0 6.8 3.4 3.4 0 0 0 0-6.8ZM24.25 51.5a1.9 1.9 0 1 0 0 3.8 1.9 1.9 0 0 0 0-3.8Zm14 0a1.9 1.9 0 1 0 0 3.8 1.9 1.9 0 0 0 0-3.8Z" />,
        ),
    },
    letter: {
        name: 'W lark',
        why: 'The W of the name, with its last stroke looking up.',
        Shape: drawn(
            <>
                <path
                    d="M7.5 25 18 52 29.5 29 41 52 49 26"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="10.5"
                    strokeLinejoin="round"
                    strokeLinecap="round"
                />
                <path d="M48 6a12 12 0 0 1 11.3 8L64 18l-4.7 3.5A12 12 0 1 1 48 6Zm3 7.5a3 3 0 1 0 0 6 3 3 0 0 0 0-6Z" />
            </>,
        ),
    },
} satisfies Record<string, { name: string; why: string; Shape: Shape }>;

export type MarkKey = keyof typeof MARKS;
export type { Shape };
