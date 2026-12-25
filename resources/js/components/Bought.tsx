import ItemCount from '@/components/ItemCount';
import { boughtTogether } from '@/lib/queue';
import type { SoldItem } from '@/types';

/** All that was bought with an order, a package's items under it, and no amounts (018 AS7-2). */
export default function Bought({
    items,
    labelledBy,
}: {
    items: SoldItem[];
    /** The id of its heading. */
    labelledBy: string;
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
                        </li>
                    ))
                ),
            )}
        </ul>
    );
}
