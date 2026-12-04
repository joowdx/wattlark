import type { ReactNode } from 'react';

/** A page or section heading with a line under it, as in the starter kit. */
export default function Heading({
    title,
    description,
    variant = 'default',
    id,
    children,
}: {
    title: string;
    description?: ReactNode;
    variant?: 'default' | 'small';
    id?: string;
    children?: ReactNode;
}) {
    return (
        <header className={variant === 'small' ? '' : 'mb-2 space-y-0.5'}>
            <div className="flex flex-wrap items-center justify-between gap-2">
                {variant === 'small' ? (
                    <h2 id={id} className="mb-0.5 text-base font-medium">
                        {title}
                    </h2>
                ) : (
                    <h1
                        id={id}
                        className="text-xl font-semibold tracking-tight"
                    >
                        {title}
                    </h1>
                )}
                {children}
            </div>
            {description && (
                <p className="text-sm text-muted-foreground">{description}</p>
            )}
        </header>
    );
}
