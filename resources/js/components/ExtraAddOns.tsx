import AddOnsSold from '@/components/AddOnsSold';
import type { ExtraAddOn } from '@/types';

/** What a sale added to an order, each under the single item that it is for (024 AS8-5). */
export default function ExtraAddOns({ add_ons }: { add_ons: ExtraAddOn[] }) {
    const of = ({ line, piece }: ExtraAddOn) => `${line}-${piece}`;

    return [...new Set(add_ons.map(of))].map((key) => {
        const same = add_ons.filter((a) => of(a) === key);
        const name = `${same[0].with} ${same[0].piece}`;

        return (
            <div key={key} className="text-foreground">
                <p>{name}</p>
                <ul aria-label={name} className="max-w-96 pl-5">
                    {same.map((a) => (
                        <li key={a.item_id}>
                            <AddOnsSold add_ons={[a]} />
                        </li>
                    ))}
                </ul>
            </div>
        );
    });
}
