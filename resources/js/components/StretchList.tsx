import { ShopTime } from '@/components/ShopTime';
import type { Stretch } from '@/types';

/** Stretches the plug could not see, each with its start, end and cause (004 US2). */
export default function StretchList({
    stretches,
    tz,
}: {
    stretches: Stretch[];
    tz: string;
}) {
    return stretches.length === 0 ? null : (
        <ul className="flex flex-col gap-0.5 text-sm">
            {stretches.map((s) => (
                <li key={`${s.cause}-${s.from_ms}`} data-stretch={s.cause}>
                    {s.cause_label}:{' '}
                    <ShopTime ms={s.from_ms} tz={tz} seconds={false} /> to{' '}
                    {s.open ? (
                        'now, still going'
                    ) : (
                        <ShopTime ms={s.to_ms} tz={tz} seconds={false} />
                    )}
                </li>
            ))}
        </ul>
    );
}
