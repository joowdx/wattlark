import { X } from 'lucide-react';
import { useRef } from 'react';
import LinePhotos from '@/components/LinePhotos';
import NumberedRows, { focusRow } from '@/components/NumberedRows';
import { Button } from '@/components/ui/button';
import { pieceName } from '@/lib/linePhotos';
import type { Piece, PictureLimit, Taken } from '@/lib/linePhotos';
import type { Asks } from '@/types';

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
    const nameAt = (at: number) => pieceName(name, at, pieces.length, within);

    return (
        <div className="flex flex-col gap-1">
            <NumberedRows
                list={list}
                label={`Photos of ${within ? `${name}, ${within}` : name}`}
                keys={pieces.map(({ key }) => key)}
            >
                {(at) => {
                    const { key, taken } = pieces[at];

                    return (
                        <>
                            <LinePhotos
                                shopId={shopId}
                                id={`${id}-${key}`}
                                name={nameAt(at)}
                                asks={asks}
                                taken={taken}
                                limit={limit}
                                onTake={(change) => onTake(key, change)}
                            />
                            {pieces.length > 1 && onRemove && (
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    className="shrink-0 text-muted-foreground"
                                    aria-label={`Remove ${nameAt(at)}`}
                                    onClick={() => {
                                        focusRow(list, at + 1, at - 1);
                                        onRemove(at);
                                    }}
                                >
                                    <X />
                                </Button>
                            )}
                        </>
                    );
                }}
            </NumberedRows>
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
