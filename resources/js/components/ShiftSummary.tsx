import type { ReactNode } from 'react';
import LateTimes from '@/components/LateTimes';
import {
    MethodFigure,
    eitherMethod,
    ofMethod,
} from '@/components/MethodTotals';
import ShiftAdjustment from '@/components/ShiftAdjustment';
import { ShopTime } from '@/components/ShopTime';
import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import { withDevice } from '@/lib/labels';
import type { MethodTotal, Money, ShiftSummary as Summary } from '@/types';

/**
 * What a shift took and what the drawer should hold (003 AS1-5): the float plus cash sales is
 * expected; other payments are not in the drawer. A closed shift adds the count and the difference, and shows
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
    const atClosing = shift.methods_at_closing;
    const rows: [string, ReactNode, string?][] = [
        ['Float', shift.float.text],
        [
            'Cash sales',
            (shift.cash_at_closing ?? shift.cash).text,
            notes(
                nowText(shift.cash, shift.cash_at_closing),
                shift.owner_cash &&
                    `${shift.owner_cash.text} of it sold by the owner.`,
            ),
        ],
        ...eitherMethod(atClosing ?? [], shift.methods).map(
            (method): [string, ReactNode, string] => [
                `${method.name} sales`,
                <MethodFigure
                    total={ofMethod(atClosing ?? shift.methods, method.id)}
                    within={{ shift: shift.id }}
                />,
                methodNote(method.id, shift.methods, atClosing),
            ],
        ),
        ['Expected in the drawer', shift.expected.text],
    ];

    if (shift.counted) {
        rows.push(['Counted', shift.counted.text]);
        rows.push([
            'Difference',
            shift.difference?.text,
            differenceWord(shift.difference),
        ]);
    }

    if (shift.voided.minor > 0) {
        rows.push(['Voided', shift.voided.text]);
    }

    return (
        <Card>
            <CardHeader>
                <CardTitle>{title}</CardTitle>
                <CardDescription>
                    {withDevice(shift.attendant, shift.opened_device)}, opened{' '}
                    <ShopTime ms={shift.opened_ms} tz={tz} seconds={false} />
                    {shift.closed_ms !== null && (
                        <>
                            , closed{' '}
                            <ShopTime
                                ms={shift.closed_ms}
                                tz={tz}
                                seconds={false}
                            />
                        </>
                    )}
                    <ShiftLateTimes shift={shift} />
                </CardDescription>
            </CardHeader>
            <CardContent>
                <dl className="grid grid-cols-[1fr_auto] gap-x-4 gap-y-2 text-sm">
                    {rows.map(([label, amount, note], i) => (
                        <div key={i} className="contents">
                            <dt className="text-muted-foreground">
                                {label}
                                {note && (
                                    <span className="block text-xs">
                                        {note}
                                    </span>
                                )}
                            </dt>
                            <dd className="text-right font-medium tabular-nums">
                                {amount}
                            </dd>
                        </div>
                    ))}
                </dl>
                <ShiftAdjustment shift={shift} />
                {shift.pending_count > 0 && (
                    <p className="mt-3 text-sm text-muted-foreground">
                        {shift.pending_count === 1
                            ? '1 void request is waiting for the owner.'
                            : `${shift.pending_count} void requests are waiting for the owner.`}
                    </p>
                )}
            </CardContent>
        </Card>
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

function methodNote(
    id: string,
    now: MethodTotal[],
    atClosing: MethodTotal[] | null,
): string {
    const [then, since] = [ofMethod(atClosing ?? now, id), ofMethod(now, id)];
    const changed = then?.total.minor !== since?.total.minor;

    return `${changed ? `${since?.total.text ?? 'None'} now. ` : ''}Not in the drawer.`;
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
