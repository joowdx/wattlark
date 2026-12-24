import LateTimes from '@/components/LateTimes';
import SectionHeading from '@/components/SectionHeading';
import StatTile from '@/components/StatTile';
import ShiftAdjustment from '@/components/ShiftAdjustment';
import { DayTime } from '@/components/ShopTime';
import { withDevice } from '@/lib/labels';
import type { Money, ShiftSummary as Summary } from '@/types';

/**
 * What a shift took and what the drawer should hold (003 AS1-5): the float plus cash sales is
 * expected; GCash is not in the drawer. A closed shift adds the count and the difference, and shows
 * the sales it had at its closing, so the figures add up; what they are now stands beside them.
 */
export default function ShiftSummary({
    shift,
    tz,
    title = 'This shift',
}: {
    shift: Summary;
    tz: string;
    title?: string;
}) {
    const rows: [string, Money | null, string?][] = [
        ['Float', shift.float],
        [
            'Cash sales',
            shift.cash_at_closing ?? shift.cash,
            notes(
                nowText(shift.cash, shift.cash_at_closing),
                shift.owner_cash &&
                    `${shift.owner_cash.text} of it sold by the owner.`,
            ),
        ],
        [
            'GCash sales',
            shift.gcash_at_closing ?? shift.gcash,
            notes(
                nowText(shift.gcash, shift.gcash_at_closing),
                'Not in the drawer.',
            ),
        ],
        ['Expected in the drawer', shift.expected],
    ];

    if (shift.counted) {
        rows.push(['Counted', shift.counted]);
        rows.push([
            'Difference',
            shift.difference,
            differenceWord(shift.difference),
        ]);
    }

    if (shift.voided.minor > 0) {
        rows.push(['Voided', shift.voided]);
    }

    return (
        <section aria-label={title} className="flex flex-col gap-4">
            <SectionHeading
                note={
                    <>
                        {withDevice(shift.attendant, shift.opened_device)},
                        opened <DayTime ms={shift.opened_ms} tz={tz} />
                        {shift.closed_ms !== null && (
                            <>
                                , closed{' '}
                                <DayTime ms={shift.closed_ms} tz={tz} />
                            </>
                        )}
                        <ShiftLateTimes shift={shift} />
                    </>
                }
            >
                {title}
            </SectionHeading>
            <dl className="grid grid-cols-[repeat(auto-fit,minmax(8.75rem,1fr))] gap-3 phone:grid-cols-2">
                {rows.map(([label, amount, note]) => (
                    <StatTile key={label} label={label} value={amount?.text}>
                        {note && (
                            <dd className="mt-1 text-sm text-muted-foreground">
                                {note}
                            </dd>
                        )}
                    </StatTile>
                ))}
            </dl>
            <ShiftAdjustment shift={shift} />
            {shift.pending_count > 0 && (
                <p className="text-warning">
                    {shift.pending_count === 1
                        ? '1 void request is waiting for the owner.'
                        : `${shift.pending_count} void requests are waiting for the owner.`}
                </p>
            )}
        </section>
    );
}

/** Both times of an opening and a closing that arrived late (013 AS6-1). */
export function ShiftLateTimes({ shift }: { shift: Summary }) {
    return (
        <>
            <LateTimes
                verb="Opened"
                ms={shift.opened_ms}
                arrivedMs={shift.opened_arrived_ms}
                certain={shift.opened_certain}
            />
            {shift.closed_ms !== null && (
                <LateTimes
                    verb="Closed"
                    ms={shift.closed_ms}
                    arrivedMs={shift.closed_arrived_ms ?? shift.closed_ms}
                    certain={shift.closed_certain ?? true}
                />
            )}
        </>
    );
}

/** `₱1420.00 now.` when that is not what it was at the closing. */
function nowText(now: Money, atClosing: Money | null): string | null {
    return atClosing && atClosing.minor !== now.minor
        ? `${now.text} now.`
        : null;
}

function notes(...parts: (string | null)[]): string | undefined {
    return parts.filter(Boolean).join(' ') || undefined;
}

function differenceWord(difference: Money | null): string | undefined {
    if (!difference || difference.minor === 0) {
        return difference ? 'The drawer matches.' : undefined;
    }

    return difference.minor > 0 ? 'More than expected.' : 'Less than expected.';
}
