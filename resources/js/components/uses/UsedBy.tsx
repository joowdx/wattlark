import Picture from '@/components/Picture';
import { amountText } from '@/lib/packs';
import type { CatalogueItem } from '@/types';

/** In the form of a product: which items use it, and how much (027 AS1-7). */
export default function UsedBy({
    id,
    product,
    items,
}: {
    id: string;
    product: CatalogueItem;
    /** The whole price list, for the pictures. */
    items: CatalogueItem[];
}) {
    const users = product.used_by ?? [];

    return (
        <section
            aria-labelledby={`${id}-used-by`}
            className="flex flex-col gap-3"
        >
            <h3 id={`${id}-used-by`} className="text-sm font-medium">
                Used by
            </h3>
            {users.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                    Nothing uses it yet. Set it in the form of a wash, a dry or
                    a service.
                </p>
            ) : (
                <ul className="flex flex-col gap-3">
                    {users.map(({ item_id, name, amount }) => {
                        const { kind, icon, colour } =
                            items.find((i) => i.id === item_id) ?? PLAIN;

                        return (
                            <li
                                key={item_id}
                                className="flex items-center gap-3"
                            >
                                <Picture
                                    kind={kind}
                                    icon={icon}
                                    colour={colour}
                                    size={44}
                                />
                                <div className="min-w-0 flex-1">
                                    <p className="font-semibold wrap-anywhere">
                                        {name}
                                    </p>
                                    <p className="text-sm text-muted-foreground">
                                        {amountText(amount, product.unit)}
                                    </p>
                                </div>
                            </li>
                        );
                    })}
                </ul>
            )}
        </section>
    );
}

const PLAIN = { kind: 'service', icon: null, colour: null } as const;
