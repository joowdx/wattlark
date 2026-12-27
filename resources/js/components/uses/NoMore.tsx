import { noMoreText } from '@/lib/usesText';
import type { UsedBy } from '@/types';
import { cn } from '@/lib/utils';

/** Names what will use a product no more; nothing for one that nothing uses (027 AS1-6). */
export default function NoMore({
    id,
    of,
    className,
}: {
    id?: string;
    of: UsedBy[];
    className?: string;
}) {
    return (
        of.length > 0 && (
            <strong
                id={id}
                className={cn(
                    'block font-semibold wrap-anywhere text-warning',
                    className,
                )}
            >
                {noMoreText(of)}
            </strong>
        )
    );
}
