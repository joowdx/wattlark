import { Badge } from '@/components/ui/badge';
import { stateText, useLabels } from '@/lib/labels';

/**
 * A machine or plug state in words ("Recording", "Not recording", "Relay off") as a badge: a gap
 * is destructive, recording is quiet, anything else is secondary.
 */
export default function GapBadge({
    state,
    className,
}: {
    state: string;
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
            {stateText(labels, state)}
        </Badge>
    );
}
