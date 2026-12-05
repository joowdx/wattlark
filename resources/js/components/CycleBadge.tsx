import { Badge } from '@/components/ui/badge';
import { cycleFlags, cycleText, useLabels } from '@/lib/labels';
import type { Cycle } from '@/types';
import { cn } from '@/lib/utils';

/**
 * A cycle's status, then why it is incomplete, then each flag, all in words: a flag never shows
 * by colour alone (FR-016). Incomplete is destructive, in progress is the primary colour.
 */
export default function CycleBadge({
    cycle,
    className,
    notesOnly = false,
}: {
    cycle: Pick<
        Cycle,
        | 'status'
        | 'incomplete_reason'
        | 'spans_gap'
        | 'boundary_uncertain'
        | 'profile_not_validated'
    >;
    className?: string;
    /** Only the reason and flags, where the status is already said in words nearby. */
    notesOnly?: boolean;
}) {
    const labels = useLabels();
    const notes = [
        ...(cycle.incomplete_reason ? [cycle.incomplete_reason] : []),
        ...cycleFlags(cycle),
    ];

    if (notesOnly && notes.length === 0) {
        return null;
    }

    return (
        <span
            data-cycle-status={cycle.status}
            className={cn('flex flex-wrap items-center gap-1.5', className)}
        >
            {!notesOnly && (
                <Badge
                    variant={
                        cycle.status === 'incomplete'
                            ? 'destructive'
                            : cycle.status === 'in_progress'
                              ? 'default'
                              : 'outline'
                    }
                >
                    {cycleText(labels, cycle.status)}
                </Badge>
            )}
            {notes.map((code) => (
                <Badge key={code} variant="secondary" data-flag={code}>
                    {cycleText(labels, code)}
                </Badge>
            ))}
        </span>
    );
}
