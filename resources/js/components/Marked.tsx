import type { ReactNode } from 'react';

/** The name of a row with a badge beside it. */
export default function Marked({
    mark,
    children,
}: {
    mark: ReactNode;
    children: string;
}) {
    return (
        <span className="flex flex-wrap items-center gap-2">
            {children}
            {mark}
        </span>
    );
}
