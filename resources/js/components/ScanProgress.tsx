import { Progress } from '@/components/ui/progress';
import { useScanProgress } from '@/hooks/useScanProgress';
import type { ScanProgress as At } from '@/hooks/useScanProgress';

/** How far the scan is, and which network it searches now (022 AS2-18). */
export default function ScanProgress({ shopId }: { shopId: string }) {
    const at = useScanProgress(shopId);
    const known = at !== null && at.of > 0;
    const says = saidOf(at);

    return (
        <div className="flex flex-col gap-2">
            <Progress
                aria-label="Search for meters"
                aria-valuetext={says}
                // The end is when the list comes, after the last network.
                value={known ? (at.done / (at.of + 1)) * 100 : null}
            />
            <p className="text-sm text-muted-foreground tabular-nums">{says}</p>
            <p className="text-sm text-muted-foreground">
                Keep this open until the search is done.
            </p>
        </div>
    );
}

function saidOf(at: At | null): string {
    if (!at || at.of === 0) {
        return 'Finding your networks…';
    }

    return at.network
        ? `Searching ${at.network} (${at.done + 1} of ${at.of} networks)`
        : 'Almost done…';
}
