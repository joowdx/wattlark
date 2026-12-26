import AddOnRow from '@/components/AddOnRow';
import type { TakenWith } from '@/lib/queue';

/** What was taken with one single item as it was sold, with prices where the list has them (024 US5). */
export default function AddOnsSold({ add_ons }: { add_ons: TakenWith[] }) {
    return add_ons.map((a, i) => (
        <AddOnRow
            key={i}
            kind={a.item_kind}
            icon={a.icon}
            colour={a.colour}
            name={a.item_name}
            quantity={a.quantity}
            {...('unit_price' in a && {
                each: a.unit_price.text,
                amount: a.total.text,
            })}
        />
    ));
}
