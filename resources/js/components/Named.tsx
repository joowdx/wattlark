import type { ReactNode } from 'react';

/** The first cell of a table's row: a picture or an `Initial`, the name, and notes under it. */
export default function Named({
    picture,
    children,
    notes,
}: {
    picture: ReactNode;
    children: ReactNode;
    notes?: ReactNode;
}) {
    return (
        <div className="flex items-center gap-3">
            {picture}
            <div className="min-w-0">
                <div className="font-semibold">{children}</div>
                {notes && (
                    <div className="flex flex-col gap-0.5 text-sm font-normal text-muted-foreground">
                        {notes}
                    </div>
                )}
            </div>
        </div>
    );
}
