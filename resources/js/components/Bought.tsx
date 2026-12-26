import ItemCount from '@/components/ItemCount';
import SoldRows from '@/components/SoldRows';
import type { Adding } from '@/components/SoldRows';
import type { ChangePhoto } from '@/hooks/useChangePhoto';
import { boughtTogether } from '@/lib/queue';
import type { SoldItem } from '@/types';

/**
 * All that was bought with an order, a package's items under it, each with a row for the photos and the
 * add-ons of every single one and no amounts (018 AS7-2, 021 AS4-5, 024 AS5-1).
 */
export default function Bought({
    items,
    labelledBy,
    tz,
    changing,
    adding,
}: {
    items: SoldItem[];
    /** The id of its heading. */
    labelledBy: string;
    tz: string;
    /** Changes the photos of the items whose work has not started. */
    changing?: ChangePhoto;
    /** Adds to the items that offer something now. */
    adding?: Adding & { offers: (itemId: string) => boolean };
}) {
    const photos = { tz, changing };
    const addingTo = (itemId: string) =>
        adding?.offers(itemId) ? adding : undefined;

    return (
        <ul aria-labelledby={labelledBy} className="flex flex-col gap-4">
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
                            className="flex flex-col gap-1.5 pt-1.5 pl-5 text-sm"
                        >
                            {bought.items.map((item) => (
                                <li key={`${item.kind} ${item.name}`}>
                                    <ItemCount {...item} size={24} />
                                    <SoldRows thing={item} {...photos} />
                                </li>
                            ))}
                        </ul>
                        <SoldRows
                            thing={{ ...bought.package, package: null }}
                            className="pl-5"
                            adding={addingTo(bought.package.item_id)}
                            {...photos}
                        />
                    </li>
                ) : (
                    bought.items.map((item) => (
                        <li key={`${item.kind} ${item.name}`}>
                            <ItemCount
                                {...item}
                                size={42}
                                className="font-semibold"
                            />
                            <SoldRows
                                thing={item}
                                className="pl-5"
                                adding={addingTo(item.item_id)}
                                {...photos}
                            />
                        </li>
                    ))
                ),
            )}
        </ul>
    );
}
