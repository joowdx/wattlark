import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import type { At } from '@/lib/addOns';

/** All of them, or one by its number. */
export default function ForWhich({
    name,
    count,
    at,
    out = [],
    onAt,
}: {
    name: string;
    count: number;
    at: At;
    /** The places, from 0, that cannot be chosen any more. */
    out?: number[];
    onAt: (at: At) => void;
}) {
    const pill =
        'h-11 min-w-11 rounded-full bg-white/10 px-4 font-bold data-[state=on]:bg-primary data-[state=on]:text-primary-foreground';

    return (
        <ToggleGroup
            type="single"
            spacing={2}
            aria-label="For which one"
            value={String(at)}
            onValueChange={(v) => v && onAt(v === 'all' ? v : Number(v))}
            // A quantity can be 999; the tiles stay in reach.
            className="max-h-36 shrink-0 flex-wrap overflow-y-auto"
        >
            <ToggleGroupItem value="all" className={pill}>
                All {count - out.length}
            </ToggleGroupItem>
            {Array.from({ length: count }, (_, i) => i)
                .filter((i) => !out.includes(i))
                .map((i) => (
                    <ToggleGroupItem
                        key={i}
                        value={String(i)}
                        aria-label={`${name} ${i + 1}`}
                        className={pill}
                    >
                        {i + 1}
                    </ToggleGroupItem>
                ))}
        </ToggleGroup>
    );
}
