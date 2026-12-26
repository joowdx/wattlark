import Picture from '@/components/Picture';
import type { PictureProps } from '@/components/Picture';
import { times } from '@/lib/packages';

/** Something taken with a single item, with how many and what the place it is in says of its price (024). */
export default function AddOnRow({
    kind,
    icon,
    colour,
    name,
    quantity,
    each,
    amount,
}: Required<Pick<PictureProps, 'kind' | 'icon' | 'colour'>> & {
    name: string;
    quantity: number;
    /** The price of one, on a line of its own with how many. */
    each?: string;
    amount?: string;
}) {
    return (
        <p className="flex min-h-9 items-center gap-2.5 text-sm">
            <Picture kind={kind} icon={icon} colour={colour} size={32} />
            <span className="min-w-0 flex-1 font-semibold wrap-anywhere">
                {each || quantity === 1 ? name : times(quantity, name)}
                {each && (
                    <span className="block font-normal text-muted-foreground tabular-nums">
                        {quantity} × {each}
                    </span>
                )}
            </span>
            {amount && <span className="tabular-nums">{amount}</span>}
        </p>
    );
}
