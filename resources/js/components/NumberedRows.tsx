import { useState } from 'react';
import type { ReactNode, RefObject } from 'react';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';

/** The rows shown at once; a quantity can be 999. */
const ROWS = 30;

/** A row for each single item of what was sold, with its number when there are several (021 AS2-13). */
export default function NumberedRows({
    list,
    label,
    keys,
    places = [...keys.keys()],
    tall = false,
    children,
}: {
    list: RefObject<HTMLUListElement | null>;
    label: string;
    /** One for each single item. */
    keys: string[];
    /** Those that have a row; all without it. */
    places?: number[];
    /** A row can have several things under each other, and its number stays at the top. */
    tall?: boolean;
    /** The row of the single item at a place. */
    children: (at: number) => ReactNode;
}) {
    const [most, setMost] = useState(ROWS);
    const hidden = Math.min(places.length - most, ROWS);

    return (
        <>
            <ul ref={list} aria-label={label} className="flex flex-col gap-1">
                {places.slice(0, most).map((at) => (
                    <li
                        key={keys[at]}
                        tabIndex={-1}
                        className={cn(
                            'flex gap-1 rounded-md',
                            tall ? 'items-start' : 'items-center',
                        )}
                    >
                        {keys.length > 1 && (
                            <span
                                className={cn(
                                    'grid h-8 min-w-8 shrink-0 place-items-center rounded-full bg-[#383838] px-1 text-sm font-bold tabular-nums',
                                    tall && 'mt-1.5',
                                )}
                            >
                                {at + 1}
                            </span>
                        )}
                        {children(at)}
                    </li>
                ))}
            </ul>
            {hidden > 0 && (
                <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    className="self-start"
                    onClick={() => {
                        focusRow(list, most - 1);
                        setMost(most + ROWS);
                    }}
                >
                    Show {hidden} more
                </Button>
            )}
        </>
    );
}

/** The button that was pressed goes, so the keyboard goes on from the first of these rows there is. */
export const focusRow = (
    list: RefObject<HTMLUListElement | null>,
    ...places: number[]
) =>
    places
        .map((at) => list.current?.children[at] as HTMLElement | undefined)
        .find(Boolean)
        ?.focus();
