import type { ReactNode } from 'react';

/** A part of a page: its name, a line about it, and its buttons, under it when there is no room. */
export default function SectionHeading({
    id,
    note,
    actions,
    children,
}: {
    id?: string;
    note?: ReactNode;
    actions?: ReactNode;
    children: ReactNode;
}) {
    const words = (
        <div>
            <h2
                id={id}
                className="text-2xl leading-tight font-bold tracking-[-.035em] phone:text-[1.375rem]"
            >
                {children}
            </h2>
            {note && (
                <p className="mt-0.5 text-sm text-muted-foreground">{note}</p>
            )}
        </div>
    );

    if (!actions) {
        return words;
    }

    return (
        <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
            {words}
            <div className="flex flex-wrap gap-2">{actions}</div>
        </div>
    );
}
