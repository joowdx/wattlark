import { cn } from '@/lib/utils';
import type { MachineRow, Verdict } from '@/types';

const COLOURS: Partial<Record<Verdict, string>> = {
    more_counted: 'text-destructive',
    more_sold: 'text-warning',
    matches: 'text-good',
};

/**
 * A machine row's verdict in the server's words (004 FR-004), with the possible causes beside it.
 * The colour only repeats what the words say.
 */
export default function VerdictBadge({
    row,
}: {
    row: Pick<
        MachineRow,
        'verdict' | 'verdict_label' | 'causes_label' | 'hint_label'
    >;
}) {
    return (
        <span
            data-verdict={row.verdict}
            className="flex flex-col items-start gap-0.5"
        >
            <span className={cn('font-semibold', COLOURS[row.verdict])}>
                {row.verdict_label}
            </span>
            {row.causes_label && (
                <span className="text-sm text-muted-foreground">
                    {row.causes_label}
                </span>
            )}
            {row.hint_label && (
                <span className="text-sm">{row.hint_label}</span>
            )}
        </span>
    );
}
