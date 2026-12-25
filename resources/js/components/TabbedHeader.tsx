import type { ReactNode } from 'react';
import PageHeader from '@/components/PageHeader';

/**
 * The top of a page that is one of several tabs. Each page must give a picture and both lines, and
 * neither line wraps, so the tabs stand at the same height on all of them (019 FR-003, FR-033).
 */
export default function TabbedHeader({
    label,
    title,
    picture,
    now,
    about,
    children,
}: {
    label: string;
    title: string;
    picture: ReactNode;
    /** What the page has now. */
    now: ReactNode;
    /** What the page is for. */
    about: ReactNode;
    /** The tabs. */
    children: ReactNode;
}) {
    return (
        <>
            <PageHeader label={label} title={title} picture={picture}>
                <p className="truncate">{now}</p>
                <p className="mt-1 truncate text-sm">{about}</p>
            </PageHeader>
            {children}
        </>
    );
}
