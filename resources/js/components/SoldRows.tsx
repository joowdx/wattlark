import { Plus } from 'lucide-react';
import { useRef } from 'react';
import AddOnsSold from '@/components/AddOnsSold';
import NumberedRows from '@/components/NumberedRows';
import SoldPhotos from '@/components/SoldPhotos';
import { Button } from '@/components/ui/button';
import type { ChangePhoto } from '@/hooks/useChangePhoto';
import { pieceName } from '@/lib/linePhotos';
import type { Single, SoldSingles } from '@/lib/queue';
import { cn } from '@/lib/utils';

const hasPhotos = ({ asks, photos }: Single) =>
    asks !== 'no' || photos.length > 0;

/** Adds to an order that is in the queue (024 AS8-1). */
export type Adding = {
    busy: boolean;
    /** It left the shop, so nothing can be added to it (028). */
    isOut?: (single: Single) => boolean;
    onAdd: (single: Single) => void;
};

/**
 * The rows of the single items of something bought, for one that has photos or asks for them, or that
 * something was taken with (024 US5). Without photos only those have a row, but with `adding` all do.
 */
export default function SoldRows({
    thing: { name, package: within, singles },
    tz,
    changing,
    adding,
    className,
}: {
    thing: SoldSingles;
    tz: string;
    changing?: ChangePhoto;
    /** Only where the item offers add-ons now. */
    adding?: Adding;
    className?: string;
}) {
    const list = useRef<HTMLUListElement>(null);
    const photos = singles.some(hasPhotos);
    const places = [...singles.keys()].filter(
        (at) => photos || adding || singles[at].add_ons.length > 0,
    );
    const more = singles.some(({ add_ons }) => add_ons.length > 0);

    if (places.length === 0) {
        return null;
    }

    return (
        <div className={cn('mt-1.5 flex flex-col gap-1', className)}>
            <NumberedRows
                list={list}
                label={`${more || adding ? 'Each' : 'Photos of'} ${within ? `${name}, ${within.name}` : name}`}
                keys={singles.map(({ key }) => key)}
                places={places}
                tall={more || adding !== undefined}
            >
                {(at) => {
                    const each = pieceName(
                        name,
                        at,
                        singles.length,
                        within?.name,
                    );
                    const add = adding && !adding.isOut?.(singles[at]) && (
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            className="gap-1.5 px-3"
                            data-add-ons
                            aria-label={`Add-ons of ${each}`}
                            disabled={adding.busy}
                            onClick={() => adding.onAdd(singles[at])}
                        >
                            <Plus />
                            Add-ons
                        </Button>
                    );

                    return (
                        <div
                            className={cn(
                                'flex min-w-0 flex-1 flex-col',
                                singles[at].add_ons.length > 0 && 'pt-1',
                            )}
                        >
                            <AddOnsSold add_ons={singles[at].add_ons} />
                            {photos ? (
                                <SoldPhotos
                                    single={singles[at]}
                                    name={each}
                                    tz={tz}
                                    changing={changing}
                                >
                                    {add}
                                </SoldPhotos>
                            ) : (
                                add && (
                                    <div className="flex min-h-11 items-center">
                                        {add}
                                    </div>
                                )
                            )}
                        </div>
                    );
                }}
            </NumberedRows>
        </div>
    );
}
