import type { ReactNode } from 'react';
import type { Stage } from '@/types';

// One drawing a stage, each of another shape, so the groups are told apart without their colour
// (014 FR-029). The name beside it says the same, so a screen reader is not told about it.

const SIGNS: Record<Stage, { ground: string; drawing: ReactNode }> = {
    // A full basket.
    to_wash: {
        ground: '#3a3a3a',
        drawing: (
            <>
                <path d="M6 14h20l-3 12H9z" />
                <path d="M9 14c0-5 4-7 7-4 3-3 7-1 7 4M12 18v4M16 18v4M20 18v4" />
            </>
        ),
    },
    // A round window with water.
    washing: {
        ground: '#0b2c70',
        drawing: (
            <>
                <circle cx="16" cy="16" r="10" />
                <path d="M7 17c3-3 6 3 9 0s6 3 9 0" />
            </>
        ),
    },
    // A shirt on a line, dripping.
    to_dry: {
        ground: '#14514f',
        drawing: (
            <>
                <path d="M4 6h24M11 6l-5 5 3 3 2-1v8h10v-8l2 1 3-3-5-5c-2 3-8 3-10 0" />
                <path d="M12 25v2M16 25v2M20 25v2" />
            </>
        ),
    },
    // Warm air going up.
    drying: {
        ground: '#7d2013',
        drawing: (
            <path d="M9 26c-4-5 4-8 0-13s3-6 1-8M16 26c-4-5 4-8 0-13s3-6 1-8M23 26c-4-5 4-8 0-13s3-6 1-8" />
        ),
    },
    // A folded stack.
    to_fold: {
        ground: '#5a3a86',
        drawing: (
            <>
                <rect x="6" y="19" width="20" height="6" rx="2" />
                <rect x="8" y="13" width="16" height="6" rx="2" />
                <rect x="10" y="7" width="12" height="6" rx="2" />
            </>
        ),
    },
    // A list to work through.
    to_do: {
        ground: '#3a3a3a',
        drawing: (
            <>
                <path d="M9 7h14a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2z" />
                <path d="M12 4h8v5h-8zM12 15h8M12 20h5" />
            </>
        ),
    },
    // A shoe being cleaned.
    in_progress: {
        ground: '#6b3a7a',
        drawing: (
            <>
                <path d="M4 23c0-5 0-9 1-11l5 3 4-4c3 5 8 7 12 8c2 1 2 3 2 5H4zM4 20h24" />
                <path d="M22 5v6M19 8h6" />
            </>
        ),
    },
    // A tied bag with a check mark.
    ready: {
        ground: '#0f5c2c',
        drawing: (
            <>
                <path d="M12 5h8l-2 5c5 2 8 7 8 11 0 4-2 6-6 6h-8c-4 0-6-2-6-6 0-4 3-9 8-11z" />
                <path d="m12 19 3 3 6-6" />
            </>
        ),
    },
    // An open hand under a bag.
    released: {
        ground: '#3a3a3a',
        drawing: (
            <>
                <path d="M12 4h8v9h-8z" />
                <path d="M4 20h7l4 2h6M4 27h15l9-7" />
            </>
        ),
    },
};

export default function StageSign({ stage }: { stage: Stage }) {
    const { ground, drawing } = SIGNS[stage];

    return (
        <svg
            aria-hidden="true"
            data-sign={stage}
            viewBox="0 0 32 32"
            className="size-9 shrink-0 rounded-lg p-1"
            style={{ backgroundColor: ground }}
            fill="none"
            stroke="#fff"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
        >
            {drawing}
        </svg>
    );
}
