import ItemCount from '@/components/ItemCount';
import type { SaleLine } from '@/types';

/** What was in the package of a line, under it where sales are listed; nothing for any other item. */
export default function SoldParts({
    line: { item_name, quantity, parts },
}: {
    line: SaleLine;
}) {
    if (parts.length === 0) {
        return null;
    }

    const each = quantity > 1;

    return (
        <ul
            aria-label={`In ${each ? 'each ' : ''}${item_name}`}
            className="flex max-w-64 flex-col gap-1.5 py-1.5 pl-5"
        >
            {each && <li className="text-muted-foreground">In each</li>}
            {parts.map((part, i) => (
                <li key={i}>
                    <ItemCount
                        kind={part.item_kind}
                        icon={part.icon}
                        colour={part.colour}
                        size={24}
                        name={part.item_name}
                        quantity={part.quantity}
                    />
                </li>
            ))}
        </ul>
    );
}
