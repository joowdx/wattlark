import { X } from 'lucide-react';
import { useRef } from 'react';
import type { ReactNode } from 'react';
import LinePhotos from '@/components/LinePhotos';
import NumberedRows, { focusRow } from '@/components/NumberedRows';
import { Button } from '@/components/ui/button';
import { pieceName } from '@/lib/linePhotos';
import type { AskedPiece, PictureLimit, Taken } from '@/lib/linePhotos';

/**
 * A row for each single item of what was sold, with its number and its own photos (021 AS2-13) and
 * add-ons (024 AS2-5).
 */
export default function ItemPhotos({
    shopId,
    id,
    name,
    within,
    pieces,
    limit,
    error,
    addOns,
    onTake,
    onRemove,
}: {
    shopId: string;
    id: string;
    /** The item's. */
    name: string;
    /** The name of the package that it is in. */
    within?: string;
    pieces: AskedPiece[];
    limit: PictureLimit;
    /** What the server said when the sale was sent. */
    error?: string;
    /** For what offers them: those taken with the one at a place, and the button for more. */
    addOns?: (
        at: number,
        name: string,
    ) => { taken: ReactNode; pick: ReactNode };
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
                label={`${addOns ? 'Add-ons' : 'Photos'} of ${within ? `${name}, ${within}` : name}`}
                tall={addOns !== undefined}
                keys={pieces.map(({ key }) => key)}
            >
                {(at) => {
                    const { key, asks, taken } = pieces[at];
                    const own = addOns?.(at, nameAt(at));

                    return (
                        <>
                            <div className="flex min-w-0 flex-1 flex-col gap-1.5">
                                {own?.taken}
                                <LinePhotos
                                    shopId={shopId}
                                    id={`${id}-${key}`}
                                    name={nameAt(at)}
                                    asks={asks}
                                    taken={taken}
                                    limit={limit}
                                    onTake={(change) => onTake(key, change)}
                                >
                                    {own?.pick}
                                </LinePhotos>
                            </div>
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
