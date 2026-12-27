import AddOnRow from '@/components/AddOnRow';
import type { TakenAddOn } from '@/lib/addOns';
import { moneyText } from '@/lib/money';

/** What was taken with one single item, each with how many and its amount (024 AS2-4). */
export default function AddOnsTaken({
    taken,
    currency,
}: {
    taken: TakenAddOn[];
    currency: string;
}) {
    return taken.map(({ item, quantity }) => (
        <AddOnRow
            key={item.id}
            {...item}
            quantity={quantity}
            amount={moneyText(quantity * item.price.minor, currency)}
        />
    ));
}
