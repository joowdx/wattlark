import Picture from '@/components/Picture';
import { productUsers, userAmountText, variantName } from '@/lib/usesText';
import type { ProductUser } from '@/lib/usesText';
import type { CatalogueItem } from '@/types';

/** In the form of a product: which items use it, and how much (027 AS1-7). */
export default function UsedBy({
    id,
    products,
    family,
    items,
}: {
    id: string;
    /** The product, or each of its variants. */
    products: CatalogueItem[];
    /** The name of the item that they are variants of. */
    family?: string;
    /** The whole price list, for the pictures. */
    items: CatalogueItem[];
}) {
    const users = products.flatMap((product) =>
        productUsers(product.used_by ?? []).map((user) => ({ user, product })),
    );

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
                    {users.map(({ user, product }) => {
                        const { kind, icon, colour } = pictured(user, items);

                        return (
                            <li
                                key={`${product.id}-${user.id}`}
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
                                        {user.name}
                                    </p>
                                    <p className="text-sm text-muted-foreground">
                                        {family &&
                                            `${variantName(product.name, family)}: `}
                                        {userAmountText(user, product.unit)}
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

const pictured = ({ id, rows }: ProductUser, items: CatalogueItem[]) =>
    items.find(
        (i) => i.id === id || rows.some((row) => row.item_id === i.id),
    ) ?? PLAIN;
