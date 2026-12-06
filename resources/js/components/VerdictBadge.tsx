import { Badge } from '@/components/ui/badge';
import type { MachineRow, Verdict } from '@/types';

const variants: Record<
    Verdict,
    'default' | 'secondary' | 'destructive' | 'outline'
> = {
    more_counted: 'destructive',
    more_sold: 'destructive',
    cannot_check: 'outline',
    uncertain: 'outline',
    not_validated: 'outline',
    not_metered: 'outline',
    matches: 'secondary',
};

/**
 * A machine row's verdict in the server's words (004 FR-004), with the possible causes beside it.
 * The colour only repeats what the words say.
 */
export default function VerdictBadge({
    row,
}: {
    row: Pick<MachineRow, 'verdict' | 'verdict_label' | 'causes_label'>;
}) {
    return (
        <span
            data-verdict={row.verdict}
            className="flex flex-col items-start gap-1"
        >
            <Badge
                variant={variants[row.verdict]}
                className="h-auto whitespace-normal"
            >
                {row.verdict_label}
            </Badge>
            {row.causes_label && (
                <span className="text-sm text-muted-foreground">
                    {row.causes_label}
                </span>
            )}
        </span>
    );
}
