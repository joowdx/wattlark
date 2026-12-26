import { useRef } from 'react';
import AddOnsSold from '@/components/AddOnsSold';
import NumberedRows from '@/components/NumberedRows';
import SoldPhotos from '@/components/SoldPhotos';
import type { ChangePhoto } from '@/hooks/useChangePhoto';
import { pieceName } from '@/lib/linePhotos';
import type { Single, SoldSingles } from '@/lib/queue';
import { cn } from '@/lib/utils';

const hasPhotos = ({ asks, photos }: Single) =>
    asks !== 'no' || photos.length > 0;

/**
 * The rows of the single items of something bought, for one that has photos or asks for them, or that
 * something was taken with (024 US5). Without photos only those have a row.
 */
export default function SoldRows({
    thing: { name, package: within, singles },
    tz,
    changing,
    className,
}: {
    thing: SoldSingles;
    tz: string;
    changing?: ChangePhoto;
    className?: string;
}) {
    const list = useRef<HTMLUListElement>(null);
    const photos = singles.some(hasPhotos);
    const places = [...singles.keys()].filter(
        (at) => photos || singles[at].add_ons.length > 0,
    );
    const more = singles.some(({ add_ons }) => add_ons.length > 0);

    if (places.length === 0) {
        return null;
    }

    return (
        <div className={cn('mt-1.5 flex flex-col gap-1', className)}>
            <NumberedRows
                list={list}
                label={`${more ? 'Each' : 'Photos of'} ${within ? `${name}, ${within.name}` : name}`}
                keys={singles.map(({ key }) => key)}
                places={places}
                tall={more}
            >
                {(at) => (
                    <div
                        className={cn(
                            'flex min-w-0 flex-1 flex-col',
                            singles[at].add_ons.length > 0 && 'pt-1',
                        )}
                    >
                        <AddOnsSold add_ons={singles[at].add_ons} />
                        {photos && (
                            <SoldPhotos
                                single={singles[at]}
                                name={pieceName(
                                    name,
                                    at,
                                    singles.length,
                                    within?.name,
                                )}
                                tz={tz}
                                changing={changing}
                            />
                        )}
                    </div>
                )}
            </NumberedRows>
        </div>
    );
}
