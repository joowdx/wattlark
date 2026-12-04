import type { ReactNode } from 'react';
import type { Section } from '@/lib/nav';

// The bottom-bar icons (DESIGN.md "Navigation"): 20px inline outline SVGs, 1.6 stroke,
// currentColor. Inline, so nothing is fetched.

const PATHS: Record<Section, ReactNode> = {
    status: <path d="M3 12h4l2.5-6 5 12L17 12h4" />,
    events: <path d="M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01" />,
    setup: (
        <>
            <path d="M4 7h10M18 7h2M4 17h4M12 17h8" />
            <circle cx="16" cy="7" r="2" />
            <circle cx="10" cy="17" r="2" />
        </>
    ),
    system: (
        <>
            <rect x="4" y="4" width="16" height="6" rx="1" />
            <rect x="4" y="14" width="16" height="6" rx="1" />
            <path d="M8 7h.01M8 17h.01" />
        </>
    ),
};

export default function NavIcon({ section }: { section: Section }) {
    return (
        <svg
            width="20"
            height="20"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            aria-hidden="true"
        >
            {PATHS[section]}
        </svg>
    );
}
