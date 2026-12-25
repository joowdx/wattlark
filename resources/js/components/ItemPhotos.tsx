import { X } from 'lucide-react';
import { useRef, useState } from 'react';
import LinePhotos from '@/components/LinePhotos';
import { Button } from '@/components/ui/button';
import { pieceName } from '@/lib/linePhotos';
import type { Piece, PictureLimit, Taken } from '@/lib/linePhotos';
import type { Asks } from '@/types';

/** The rows shown at once; a quantity can be 999. */
const ROWS = 30;

/** A row for each single item of what was sold, with its number and its own photos (021 AS2-13). */
export default function ItemPhotos({
    shopId,
    id,
    name,
    within,
    asks,
    pieces,
    limit,
    error,
    onTake,
    onRemove,
}: {
    shopId: string;
    id: string;
    /** The item's. */
    name: string;
    /** The name of the package that it is in. */
    within?: string;
    asks: Asks;
    pieces: Piece[];
    limit: PictureLimit;
    /** What the server said when the sale was sent. */
    error?: string;
    /** Changes what is taken for the single item with the key. */
    onTake: (key: string, change: (taken: Taken) => Taken) => void;
    /** Takes off the single item at a place; missing where that cannot be done one by one. */
    onRemove?: (at: number) => void;
}) {
    const list = useRef<HTMLUListElement>(null);
    const [most, setMost] = useState(ROWS);
    const numbered = pieces.length > 1;
    const hidden = Math.min(pieces.length - most, ROWS);
    const nameAt = (at: number) => pieceName(name, at, pieces.length, within);
    /** The button that was pressed goes, so the keyboard goes on from a row beside it. */
    const focusRow = (...places: number[]) =>
        places
            .map((at) => list.current?.children[at] as HTMLElement | undefined)
            .find(Boolean)
            ?.focus();

    return (
        <div className="flex flex-col gap-1">
            <ul
                ref={list}
                aria-label={`Photos of ${within ? `${name}, ${within}` : name}`}
                className="flex flex-col gap-1"
            >
                {pieces.slice(0, most).map(({ key, taken }, at) => (
                    <li
                        key={key}
                        tabIndex={-1}
                        className="flex items-center gap-1 rounded-md"
                    >
                        {numbered && (
                            <span className="grid h-8 min-w-8 shrink-0 place-items-center rounded-full bg-[#383838] px-1 text-sm font-bold tabular-nums">
                                {at + 1}
                            </span>
                        )}
                        <LinePhotos
                            shopId={shopId}
                            id={`${id}-${key}`}
                            name={nameAt(at)}
                            asks={asks}
                            taken={taken}
                            limit={limit}
                            onTake={(change) => onTake(key, change)}
                        />
                        {numbered && onRemove && (
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon"
                                className="shrink-0 text-muted-foreground"
                                aria-label={`Remove ${nameAt(at)}`}
                                onClick={() => {
                                    focusRow(at + 1, at - 1);
                                    onRemove(at);
                                }}
                            >
                                <X />
                            </Button>
                        )}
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
                        focusRow(most - 1);
                        setMost(most + ROWS);
                    }}
                >
                    Show {hidden} more
                </Button>
            )}
            {error && (
                <p
                    role="alert"
                    className="text-sm font-semibold wrap-anywhere text-destructive"
                >
                    {error}
                </p>
            )}
        </div>
    );
}
