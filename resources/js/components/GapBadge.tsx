import { Badge } from '@/components/ui/badge';
import { stateText, useLabels } from '@/lib/labels';

/**
 * A meter's own state in words ("Online", "Offline", "Switched off") as a badge: a gap is
 * destructive, online is quiet, anything else is secondary. `word` overrides the label, as the
 * meters page does for a server-side gap.
 */
export default function GapBadge({
    state,
    word,
    className,
}: {
    state: string;
    word?: string;
    className?: string;
}) {
    const labels = useLabels();

    return (
        <Badge
            data-state={state}
            variant={
                state === 'gap'
                    ? 'destructive'
                    : state === 'recording'
                      ? 'outline'
                      : 'secondary'
            }
            className={className}
        >
            {word ?? stateText(labels, state)}
        </Badge>
    );
}
