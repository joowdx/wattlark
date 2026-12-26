import { Link } from '@inertiajs/react';
import { useId } from 'react';
import SectionHeading from '@/components/SectionHeading';
import { orders } from '@/lib/routes';
import { timeOfDay } from '@/lib/time';
import type { CheckRow } from '@/types';

/** What two tablets, or a late one, marked so that it needs the owner's eye (014 AS6-4, AS6-5). */
export default function QueueChecks({
    checks,
    tz,
}: {
    checks: CheckRow[];
    tz: string;
}) {
    const heading = useId();

    if (checks.length === 0) {
        return null;
    }

    return (
        <section aria-labelledby={heading} className="flex flex-col gap-3">
            <SectionHeading id={heading}>
                To check ({checks.length})
            </SectionHeading>
            <ul className="flex flex-col gap-1">
                {checks.map((check, i) => (
                    <li key={i}>
                        <Link
                            href={orders.show.url(check.order_id)}
                            className="inline-flex min-h-11 items-center text-warning underline underline-offset-4"
                        >
                            {checkText(check, tz)}
                        </Link>
                    </li>
                ))}
            </ul>
        </section>
    );
}

function checkText(check: CheckRow, tz: string): string {
    const { number } = check;

    switch (check.what) {
        case 'put_in_twice': {
            const run = check.kind === 'washer' ? 'wash' : 'dry';
            const which =
                check.no === null ? `the ${run}` : `${run} ${check.no}`;

            return `Two tablets marked ${which} of ${number}. It counts once, for ${check.machine} (${marked(check, tz)}).`;
        }

        case 'released_twice':
            return `${number} was released twice. The first counts (${marked(check, tz)}).`;
        case 'late_step':
            return `A step of ${number} came too late and had no effect.`;
        case 'paid_twice':
            return `${number} was paid twice. ${check.by}'s ${check.amount.text} of ${timeOfDay(check.at_ms, tz, false)} counts. Undo the wrong one.`;
        case 'added_after_release':
            return `Added after order ${number} was released.`;
        case 'added_after_void':
            return `Added after order ${number} was voided.`;
        case 'added_twice':
            return `${check.item} was added twice to ${check.with}.`;
    }
}

const marked = ({ by, at_ms }: { by: string; at_ms: number }, tz: string) =>
    `${by}, ${timeOfDay(at_ms, tz, false)}`;
