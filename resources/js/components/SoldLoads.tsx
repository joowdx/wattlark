import SectionHeading from '@/components/SectionHeading';
import { DayTime } from '@/components/ShopTime';
import { PANEL } from '@/lib/look';
import { cn } from '@/lib/utils';
import type { SoldLoads as Loads } from '@/types';

const counted = (n: number, one: string, many: string) =>
    n > 0 && `${n} ${n === 1 ? one : many}`;

/**
 * The sold washes and dries no machine has, apart from every machine: still waiting when the period
 * ended, and not done with the reason (014 AS4-3, AS4-7).
 */
export default function SoldLoads({ loads, tz }: { loads: Loads; tz: string }) {
    const waiting = [
        counted(loads.waiting.washes, 'wash', 'washes'),
        counted(loads.waiting.dries, 'dry', 'dries'),
    ].filter(Boolean);

    return waiting.length + loads.not_done.length === 0 ? null : (
        <section aria-labelledby="sold-loads" className="flex flex-col gap-3">
            <SectionHeading
                id="sold-loads"
                note="Sold, but counted for no machine."
            >
                Not in a machine
            </SectionHeading>
            <div className={cn(PANEL, 'flex flex-col gap-3')}>
                {waiting.length > 0 && (
                    <p className="font-semibold">
                        Sold and waiting: {waiting.join(', ')}
                    </p>
                )}
                {loads.not_done.length > 0 && (
                    <ul className="flex flex-col gap-2">
                        {loads.not_done.map((run, i) => (
                            <li key={`${run.order_id}-${i}`}>
                                <span className="font-semibold">
                                    Not done: {run.number},{' '}
                                    {run.kind === 'washer' ? 'Wash' : 'Dry'}
                                </span>
                                <span className="block text-sm text-muted-foreground">
                                    {run.reason}, by {run.attendant},{' '}
                                    <DayTime ms={run.ts_ms} tz={tz} />
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </section>
    );
}
