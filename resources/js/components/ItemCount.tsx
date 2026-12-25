import Picture from '@/components/Picture';
import type { PictureProps } from '@/components/Picture';
import { cn } from '@/lib/utils';

/** An item with its picture and how many of it, where it has no price of its own to say. */
export default function ItemCount({
    kind,
    icon,
    colour,
    size,
    name,
    quantity,
    className,
}: Required<Pick<PictureProps, 'kind' | 'icon' | 'colour' | 'size'>> & {
    name: string;
    quantity: number;
    className?: string;
}) {
    return (
        <div className="flex items-center gap-2.5">
            <Picture kind={kind} icon={icon} colour={colour} size={size} />
            <span className={cn('min-w-0 flex-1 wrap-anywhere', className)}>
                {name}
            </span>
            <span className="text-muted-foreground">× {quantity}</span>
        </div>
    );
}
