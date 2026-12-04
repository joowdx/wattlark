import { stateText, useLabels } from '@/lib/labels';
import { cn } from '@/lib/utils';

/**
 * A machine or plug state in words ("Recording", "Gap", "Relay off"). States are never coloured
 * (DESIGN.md "Don't colour a state"): anything but recording is set in 600 so it reads first.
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
        <span
            data-state={state}
            className={cn(state !== 'recording' && 'font-semibold', className)}
        >
            {stateText(labels, state)}
        </span>
    );
}
