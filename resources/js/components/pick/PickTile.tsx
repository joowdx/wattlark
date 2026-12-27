import { Check } from 'lucide-react';
import Picture from '@/components/Picture';
import { cn } from '@/lib/utils';
import type { CounterItem } from '@/types';

/** What a tile says of its item. */
export type Tile = {
    item: Pick<CounterItem, 'id' | 'kind' | 'icon' | 'colour' | 'name'>;
    picked: boolean;
    /** How many are taken, where it can be more than one. */
    count?: number;
    /** How many of several single items have it, while not all do: "1 of 3". */
    some?: string;
    /** It was sold with it before; `once` when it cannot be taken again. */
    had?: 'once' | 'more';
    /** Under the name: the price, the units on hand. */
    about: string[];
    /** Why it cannot be picked. */
    off?: string;
};

/** The inside of one tile: a picture with its mark, the name, and what is said of it (024 AS7-1). */
export default function PickTile({
    item,
    picked,
    count,
    some,
    had,
    about,
    off,
}: Tile) {
    return (
        <>
            <span
                className={cn(
                    'relative block rounded-md',
                    (picked || had) && 'ring-3 ring-offset-3 ring-offset-muted',
                    picked ? 'ring-primary' : had && 'ring-[#b3b3b3]',
                )}
            >
                <Picture
                    kind={item.kind}
                    icon={item.icon}
                    colour={item.colour}
                    className={cn(off && 'opacity-40')}
                />
                {(picked || some || had) && (
                    <span
                        className={cn(
                            'absolute top-2 right-2 grid h-7.5 min-w-7.5 place-items-center rounded-full px-1.5 text-sm font-bold shadow-lg',
                            picked
                                ? 'bg-primary text-primary-foreground'
                                : had
                                  ? 'bg-[#e2e2e2] text-background'
                                  : 'bg-background text-primary',
                        )}
                    >
                        {some ?? count ?? (
                            <Check
                                aria-hidden="true"
                                className="size-4.5 stroke-3"
                            />
                        )}
                        {count !== undefined && (
                            <span className="sr-only"> taken</span>
                        )}
                    </span>
                )}
            </span>
            <span
                className={cn(
                    'mt-2.5 block font-bold wrap-anywhere',
                    off && 'text-muted-foreground',
                )}
            >
                {item.name}
            </span>
            {about.map((said) => (
                <span
                    key={said}
                    className="block text-sm wrap-anywhere text-muted-foreground"
                >
                    {said}
                </span>
            ))}
            {off && (
                <span className="block text-sm font-semibold wrap-anywhere text-warning">
                    {off}
                </span>
            )}
        </>
    );
}
