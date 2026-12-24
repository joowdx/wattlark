import type { ReactNode } from 'react';

/** A part of a page: its name, and a line about it. */
export default function SectionHeading({
    id,
    note,
    children,
}: {
    id?: string;
    note?: ReactNode;
    children: ReactNode;
}) {
    return (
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
}
