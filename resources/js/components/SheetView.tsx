import { useEffect, useRef } from 'react';
import type { ReactNode } from 'react';

/** One question of a sheet. The one before is gone with its button, so this takes the focus. */
export default function SheetView({
    title,
    children,
}: {
    title: string;
    children: ReactNode;
}) {
    const heading = useRef<HTMLHeadingElement>(null);

    useEffect(() => heading.current?.focus(), [title]);

    return (
        <section className="flex flex-col gap-4">
            <h3
                ref={heading}
                tabIndex={-1}
                className="text-lg leading-snug font-bold wrap-anywhere outline-none"
            >
                {title}
            </h3>
            {children}
        </section>
    );
}
