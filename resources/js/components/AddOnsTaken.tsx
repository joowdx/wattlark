import Picture from '@/components/Picture';
import type { TakenAddOn } from '@/lib/addOns';
import { moneyText } from '@/lib/money';
import { times } from '@/lib/packages';

/** What was taken with one single item, each with how many and its amount (024 AS2-4). */
export default function AddOnsTaken({
    taken,
    currency,
}: {
    taken: TakenAddOn[];
    currency: string;
}) {
    return taken.map(({ item, quantity }) => (
        <p key={item.id} className="flex min-h-9 items-center gap-2.5 text-sm">
            <Picture
                kind={item.kind}
                icon={item.icon}
                colour={item.colour}
                size={32}
            />
            <span className="min-w-0 flex-1 font-semibold wrap-anywhere">
                {quantity > 1 ? times(quantity, item.name) : item.name}
            </span>
            <span className="tabular-nums">
                {moneyText(quantity * item.price.minor, currency)}
            </span>
        </p>
    ));
}
