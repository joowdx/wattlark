import { useRef } from 'react';
import NumberedRows from '@/components/NumberedRows';
import SoldPhotos from '@/components/SoldPhotos';
import type { ChangePhoto } from '@/hooks/useChangePhoto';
import { pieceName } from '@/lib/linePhotos';
import type { SoldSingles } from '@/lib/queue';

/** The rows of the single items of something bought, for one that has photos or asks for them. */
export default function SoldRows({
    thing: { name, package: within, singles },
    certain,
    tz,
    changing,
}: {
    thing: SoldSingles;
    certain: boolean;
    tz: string;
    changing?: ChangePhoto;
}) {
    const list = useRef<HTMLUListElement>(null);

    if (!singles.some((s) => s.asks !== 'no' || s.photos.length > 0)) {
        return null;
    }

    return (
        <div className="mt-1.5 flex flex-col gap-1">
            <NumberedRows
                list={list}
                label={`Photos of ${within ? `${name}, ${within.name}` : name}`}
                keys={singles.map(({ key }) => key)}
            >
                {(at) => (
                    <SoldPhotos
                        single={singles[at]}
                        name={pieceName(name, at, singles.length, within?.name)}
                        certain={certain}
                        tz={tz}
                        changing={changing}
                    />
                )}
            </NumberedRows>
        </div>
    );
}
