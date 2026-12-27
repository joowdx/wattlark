import { cn } from '@/lib/utils';

/** Which one of several single items a row is of, by its place from 0. */
export default function PlaceNumber({
    at,
    className,
}: {
    at: number;
    className?: string;
}) {
    return (
        <span
            className={cn(
                'grid h-8 min-w-8 shrink-0 place-items-center rounded-full bg-[#383838] px-1 text-sm font-bold tabular-nums',
                className,
            )}
        >
            {at + 1}
        </span>
    );
}
