import ItemCount from '@/components/ItemCount';
import ServicePhotos from '@/components/ServicePhotos';
import { boughtTogether } from '@/lib/queue';
import type { SoldItem } from '@/types';

/**
 * All that was bought with an order, a package's items under it, each with its photos and no amounts
 * (018 AS7-2, 021 AS4-5).
 */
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
        <ul
            aria-labelledby={labelledBy}
            className="flex max-w-80 flex-col gap-2.5"
        >
            {boughtTogether(items).map((bought) =>
                bought.package ? (
                    <li key={`package ${bought.package.name}`}>
                        <ItemCount
                            {...bought.package}
                            kind="package"
                            size={42}
                            className="font-semibold"
                        />
                        <ul
                            aria-label={`In ${bought.package.name}`}
                            className="flex flex-col gap-1.5 pt-1.5 pl-4.5 text-sm"
                        >
                            {bought.items.map((item) => (
                                <li key={`${item.kind} ${item.name}`}>
                                    <ItemCount {...item} size={24} />
                                    <ServicePhotos
                                        photos={item.photos}
                                        item={item.name}
                                        certain={certain}
                                        tz={tz}
                                    />
                                </li>
                            ))}
                        </ul>
                    </li>
                ) : (
                    bought.items.map((item) => (
                        <li key={`${item.kind} ${item.name}`}>
                            <ItemCount
                                {...item}
                                size={42}
                                className="font-semibold"
                            />
                            <ServicePhotos
                                photos={item.photos}
                                item={item.name}
                                certain={certain}
                                tz={tz}
                            />
                        </li>
                    ))
                ),
            )}
        </ul>
    );
}
