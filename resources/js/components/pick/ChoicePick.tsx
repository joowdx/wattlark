import { ChevronDown } from 'lucide-react';
import { useState } from 'react';
import Picture from '@/components/Picture';
import EraseQuestion from '@/components/pick/EraseQuestion';
import PickDialog from '@/components/pick/PickDialog';
import PickTiles from '@/components/pick/PickTiles';
import { Button } from '@/components/ui/button';
import { useErasing } from '@/hooks/useErasing';
import type { Erasing } from '@/lib/erasing';
import { onHand, tooFew } from '@/lib/unitsLeft';
import type { CounterItem } from '@/types';

/** One choice of a package in a sale: a button with its pick, which opens what else there is (024 AS7-5). */
export default function ChoicePick({
    within,
    name,
    items,
    picked,
    canPick,
    erasedBy,
    onPick,
    onErase,
}: {
    /** The package. */
    within: CounterItem;
    /** The choice's. */
    name: string;
    items: CounterItem[];
    /** The id of the pick; empty when it is gone. */
    picked: string;
    canPick: (id: string) => boolean;
    /** The photos that go when this is picked. */
    erasedBy: (id: string) => Erasing | null;
    onPick: (id: string) => void;
    onErase: (keys: string[]) => void;
}) {
    const [open, setOpen] = useState(false);
    const erasing = useErasing(onErase);
    const pick = items.find(({ id }) => id === picked);

    return (
        <>
            <PickDialog
                open={open}
                onOpenChange={setOpen}
                of={within}
                title={name}
                about={`In ${within.name}, at the same price`}
                trigger={
                    <Button
                        type="button"
                        variant="secondary"
                        aria-label={
                            pick ? `${name}: ${pick.name}, change` : undefined
                        }
                        aria-invalid={!pick || undefined}
                        className="h-auto min-h-13 w-full justify-start gap-2.5 rounded-lg bg-white/10 py-1.5 pr-3 pl-1.5 whitespace-normal hover:bg-white/15"
                    >
                        {pick ? (
                            <>
                                <Picture
                                    kind={pick.kind}
                                    icon={pick.icon}
                                    colour={pick.colour}
                                    size={36}
                                />
                                <span className="flex min-w-0 flex-col items-start text-left leading-tight wrap-anywhere">
                                    <span className="text-sm font-normal text-muted-foreground">
                                        {name}
                                    </span>
                                    {pick.name}
                                </span>
                            </>
                        ) : (
                            <span className="min-w-0 pl-2 text-left wrap-anywhere text-warning">
                                Choose {startingSmall(name)}
                            </span>
                        )}
                        <ChevronDown className="ml-auto" />
                    </Button>
                }
            >
                <PickTiles
                    label={name}
                    tiles={items.map((item) => {
                        const off = canPick(item.id) ? undefined : tooFew(item);

                        return {
                            item,
                            picked: item.id === picked,
                            about: off ? [] : onHand(item),
                            off,
                        };
                    })}
                    onTap={(id) => {
                        if (id === picked) {
                            setOpen(false);

                            return;
                        }

                        erasing.change(erasedBy(id), () => {
                            onPick(id);
                            setOpen(false);
                        });
                    }}
                />
            </PickDialog>
            <EraseQuestion {...erasing.question} />
        </>
    );
}

const startingSmall = (name: string) =>
    name.charAt(0).toLowerCase() + name.slice(1);
