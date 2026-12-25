import ServicePhotos from '@/components/ServicePhotos';
import { boughtTogether } from '@/lib/queue';
import type { SoldItem } from '@/types';

/** All that was bought with an order, with its package and photos and no amounts (018 AS7-2, 021 AS4-5). */
export default function Bought({
    items,
    labelledBy,
    tz,
    certain = true,
}: {
    items: SoldItem[];
    /** The id of its heading. */
    labelledBy: string;
    tz: string;
    /** Whether the time of the sale is sure, where that is known. */
    certain?: boolean;
}) {
    return (
        <ul aria-labelledby={labelledBy} className="flex flex-col gap-2">
            {boughtTogether(items).map((group, i) => (
                <li key={i}>
                    {group[0].package && (
                        <span className="text-sm text-muted-foreground">
                            In {group[0].package}
                        </span>
                    )}
                    <ul>
                        {group.map(({ name, quantity, photos }, j) => (
                            <li key={j} className="wrap-anywhere">
                                {quantity} × {name}
                                <ServicePhotos
                                    photos={photos}
                                    item={name}
                                    certain={certain}
                                    tz={tz}
                                />
                            </li>
                        ))}
                    </ul>
                </li>
            ))}
        </ul>
    );
}
