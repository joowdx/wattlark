import { Plus } from 'lucide-react';
import { useState } from 'react';
import AddOnTiles from '@/components/pick/AddOnTiles';
import EraseQuestion from '@/components/pick/EraseQuestion';
import ForWhich from '@/components/pick/ForWhich';
import PickDialog from '@/components/pick/PickDialog';
import { Button } from '@/components/ui/button';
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
