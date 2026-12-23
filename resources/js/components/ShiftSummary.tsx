import { ShopTime } from '@/components/ShopTime';
import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import { withDevice } from '@/lib/labels';
import type { Money, ShiftSummary as Summary } from '@/types';

/**
 * What a shift took and what the drawer should hold (003 AS1-5): the float plus cash sales is
 * expected; GCash is not in the drawer. A closed shift adds the count and the difference.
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
            shift.cash,
            shift.owner_cash
                ? `${shift.owner_cash.text} of it sold by the owner.`
                : undefined,
        ],
        ['GCash sales', shift.gcash, 'Not in the drawer.'],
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
                </CardDescription>
            </CardHeader>
            <CardContent>
                <dl className="grid grid-cols-[1fr_auto] gap-x-4 gap-y-2 text-sm">
                    {rows.map(([label, amount, note]) => (
                        <div key={label} className="contents">
                            <dt className="text-muted-foreground">
                                {label}
                                {note && (
                                    <span className="block text-xs">
                                        {note}
                                    </span>
                                )}
                            </dt>
                            <dd className="text-right font-medium tabular-nums">
                                {amount?.text}
                            </dd>
                        </div>
                    ))}
                </dl>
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

function differenceWord(difference: Money | null): string | undefined {
    if (!difference || difference.minor === 0) {
        return difference ? 'The drawer matches.' : undefined;
    }

    return difference.minor > 0 ? 'More than expected.' : 'Less than expected.';
}
