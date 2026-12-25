import { boughtTogether } from '@/lib/queue';
import type { SoldItem } from '@/types';

/** All that was bought with an order, with the package it came in and no amounts (018 AS7-2). */
export default function Bought({
    items,
    labelledBy,
}: {
    items: SoldItem[];
    /** The id of its heading. */
    labelledBy: string;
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
                        {group.map(({ name, quantity }, j) => (
                            <li key={j} className="wrap-anywhere">
                                {quantity} × {name}
                            </li>
                        ))}
                    </ul>
                </li>
            ))}
        </ul>
    );
}
