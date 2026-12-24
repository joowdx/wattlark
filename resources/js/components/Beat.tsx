import { cn } from '@/lib/utils';

const BARS = ['0s', '-.55s', '-.2s', '-.8s'];

/** Four bars that go up and down beside a machine that is running. */
export default function Beat({ className }: { className?: string }) {
    return (
        <span
            aria-hidden="true"
            className={cn('flex h-4 items-end gap-0.5', className)}
        >
            {BARS.map((delay) => (
                <i
                    key={delay}
                    data-moves="beat"
                    style={{ animationDelay: delay }}
                    className="h-full w-0.75 origin-bottom animate-beat rounded-[1px] bg-primary will-change-transform"
                />
            ))}
        </span>
    );
}
