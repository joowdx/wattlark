import { cn } from '@/lib/utils';

/** A person's first letter on a round, where a machine or an item has its picture. */
export default function Initial({
    name,
    className,
}: {
    name: string;
    className?: string;
}) {
    return (
        <span
            aria-hidden="true"
            className={cn(
                'grid size-10.5 shrink-0 place-items-center rounded-full bg-[#333] font-bold',
                className,
            )}
        >
            {name.slice(0, 1).toUpperCase()}
        </span>
    );
}
