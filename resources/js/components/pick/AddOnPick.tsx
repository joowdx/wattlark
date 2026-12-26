import { Plus } from 'lucide-react';
import { useState } from 'react';
import AddOnTiles from '@/components/pick/AddOnTiles';
import EraseQuestion from '@/components/pick/EraseQuestion';
import PickDialog from '@/components/pick/PickDialog';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { useErasing } from '@/hooks/useErasing';
import type { At, Limits } from '@/lib/addOns';
import { erasedByAddOn } from '@/lib/erasing';
import { moneyText } from '@/lib/money';
import type { CounterLine } from '@/lib/saleLines';
import type { CounterItem } from '@/types';

/** The add-ons of a line, opened from the row of one single item (024 AS2-2, AS2-17). */
export default function AddOnPick({
    line,
    of,
    name,
    place,
    currency,
    limits,
    onChange,
    onErase,
}: {
    line: CounterLine;
    /** What the line sells. */
    of: CounterItem;
    /** The single item's. */
    name: string;
    /** Its place in the line, from 0. */
    place: number;
    currency: string;
    limits: (addOn: CounterItem) => Limits;
    /** `has` is how many each single item of the line then has. */
    onChange: (addOn: CounterItem, has: number[]) => void;
    onErase: (keys: string[]) => void;
}) {
    const [open, setOpen] = useState(false);
    const [at, setAt] = useState<At>(place);
    const erasing = useErasing(onErase);

    return (
        <>
            <PickDialog
                open={open}
                onOpenChange={(now) => {
                    setAt(place);
                    setOpen(now);
                }}
                of={of}
                title="Add-ons"
                about={of.name}
                trigger={
                    <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        className="gap-1.5 px-3"
                        aria-label={`Add-ons of ${name}`}
                    >
                        <Plus />
                        Add-ons
                    </Button>
                }
                foot={
                    <>
                        <p aria-live="polite">
                            <span className="block text-sm text-muted-foreground">
                                {line.count > 1
                                    ? `Add-ons for all ${line.count}`
                                    : 'Add-ons'}
                            </span>
                            <strong className="text-xl font-bold tabular-nums">
                                {moneyText(line.addOnsMinor, currency)}
                            </strong>
                        </p>
                        <Button
                            type="button"
                            className="min-w-32"
                            onClick={() => setOpen(false)}
                        >
                            Done
                        </Button>
                    </>
                }
            >
                {line.count > 1 && (
                    <ForWhich
                        name={of.name}
                        count={line.count}
                        at={at}
                        onAt={setAt}
                    />
                )}
                <AddOnTiles
                    line={line}
                    at={at}
                    limits={limits}
                    onChange={(addOn, has) =>
                        erasing.change(erasedByAddOn(line, addOn, has), () =>
                            onChange(addOn, has),
                        )
                    }
                />
            </PickDialog>
            <EraseQuestion {...erasing.question} />
        </>
    );
}

/** All of them, or one by its number. */
function ForWhich({
    name,
    count,
    at,
    onAt,
}: {
    name: string;
    count: number;
    at: At;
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
                All {count}
            </ToggleGroupItem>
            {Array.from({ length: count }, (_, i) => (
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
