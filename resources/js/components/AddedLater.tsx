import { useId } from 'react';
import { DayTime } from '@/components/ShopTime';
import type { ExtraSale } from '@/types';

/** The other sales of an order, with its first one (024 AS8-5). */
export default function AddedLater({
    sales,
    tz,
}: {
    sales: ExtraSale[];
    tz: string;
}) {
    const heading = useId();

    return (
        sales.length > 0 && (
            <div className="mt-2 max-w-96">
                <p id={heading} className="font-semibold text-foreground">
                    Added later
                </p>
                <ul aria-labelledby={heading} className="flex flex-col gap-1">
                    {sales.map((sale) => (
                        <li
                            key={sale.id}
                            className="flex justify-between gap-4"
                        >
                            <span>
                                <DayTime ms={sale.ts_ms} tz={tz} />
                                {sale.voided && ' · Voided'}
                            </span>
                            <span className="tabular-nums">
                                {sale.total.text}
                            </span>
                        </li>
                    ))}
                </ul>
            </div>
        )
    );
}
