import { PANEL } from '@/lib/look';
import type { Money, ShiftSummary } from '@/types';

/** An amount added or taken away: `+ ₱810.00`, `− ₱90.00`. */
function change(amount: Money, taken: boolean): string {
    return `${taken ? '−' : '+'} ${amount.text.replace(/^[-−]/, '')}`;
}

/** From the expected cash stored at the closing to the one the sales give now (013 AS6-2). */
export default function ShiftAdjustment({ shift }: { shift: ShiftSummary }) {
    const a = shift.adjustment;

    if (!a) {
        return null;
    }

    const lines: [string, string][] = [
        ['Expected at closing', shift.expected.text],
    ];

    if (a.late_count > 0) {
        lines.push([
            `${a.late_count === 1 ? '1 sale' : `${a.late_count} sales`} arrived after closing`,
            change(a.late, false),
        ]);
    }

    if (a.voided_count > 0) {
        lines.push([
            `${a.voided_count === 1 ? '1 void' : `${a.voided_count} voids`} approved after closing`,
            change(a.voided, true),
        ]);
    }

    if (a.undone_count > 0) {
        lines.push([
            `${a.undone_count === 1 ? '1 payment' : `${a.undone_count} payments`} undone after closing`,
            change(a.undone, true),
        ]);
    }

    if (a.moved) {
        const out = a.moved.minor < 0;
        lines.push([
            out
                ? "Owner's sales moved to another shift"
                : "Owner's sales moved to this shift",
            change(a.moved, out),
        ]);
    }

    lines.push(['Expected now', a.expected_now.text]);

    if (a.difference_now) {
        lines.push(['Difference now', a.difference_now.text]);
    }

    return (
        <section aria-labelledby="shift-adjustment" className={PANEL}>
            <h3 id="shift-adjustment" className="mb-2 font-bold">
                Changed after closing
            </h3>
            <dl
                data-testid="adjustment"
                className="grid grid-cols-[1fr_auto] gap-x-4 gap-y-2"
            >
                {lines.map(([label, amount]) => (
                    <div key={label} className="contents">
                        <dt className="text-muted-foreground">{label}</dt>
                        <dd className="text-right font-medium tabular-nums">
                            {amount}
                        </dd>
                    </div>
                ))}
            </dl>
        </section>
    );
}
