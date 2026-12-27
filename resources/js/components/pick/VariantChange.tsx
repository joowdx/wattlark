import { ChevronDown } from 'lucide-react';
import { useState } from 'react';
import EraseQuestion from '@/components/pick/EraseQuestion';
import VariantDialog from '@/components/pick/VariantDialog';
import { Button } from '@/components/ui/button';
import { useErasing } from '@/hooks/useErasing';
import { erasedByVariant } from '@/lib/erasing';
import { pickedItem, valueNames } from '@/lib/families';
import type { CounterLine } from '@/lib/saleLines';
import type { Family, Picked } from '@/lib/variants';
import type { CounterItem } from '@/types';

/** The values of what a line sells, which open the other variants (025 AS2-6). */
export default function VariantChange({
    line,
    of,
    family,
    variants,
    currency,
    left,
    fits,
    onChange,
    onErase,
}: {
    line: CounterLine;
    /** What it sells now. */
    of: CounterItem;
    family: Family;
    variants: CounterItem[];
    currency: string;
    left: (variant: CounterItem) => number | null;
    /** Whether there is enough of `variant` for the whole line. */
    fits: (variant: CounterItem) => boolean;
    onChange: (variant: CounterItem) => void;
    /** Erases the photos of the single items with these keys. */
    onErase: (keys: string[]) => void;
}) {
    const now = of.values ?? [];
    const [open, setOpen] = useState(false);
    const [picked, setPicked] = useState<Picked>(now);
    const erasing = useErasing(onErase);
    const values = valueNames(family, now).join(', ');
    // With one option a tap decides; with more, each can be changed first.
    const waits = family.options.length > 1;
    const variant = pickedItem(variants, picked);
    const decide = (variant: CounterItem) => {
        if (variant.id === of.id) {
            setOpen(false);

            return;
        }

        erasing.change(erasedByVariant(line, variant), () => {
            onChange(variant);
            setOpen(false);
        });
    };

    return (
        <>
            <VariantDialog
                trigger={
                    <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        className="-my-1.5 -ml-2 h-auto min-h-11 max-w-full gap-1 px-2 py-1 text-left font-normal whitespace-normal"
                        aria-label={`${family.name}, ${values}, change`}
                    >
                        <span className="wrap-anywhere">{values}</span>
                        <ChevronDown />
                    </Button>
                }
                open={open}
                onOpenChange={(opens) => {
                    setPicked(now);
                    setOpen(opens);
                }}
                family={family}
                variants={variants}
                picked={picked}
                currency={currency}
                left={left}
                fits={fits}
                onTap={(tapped) => {
                    const variant = pickedItem(variants, tapped);

                    if (waits) {
                        setPicked(tapped);
                    } else if (variant) {
                        decide(variant);
                    }
                }}
                foot={
                    waits && (
                        <>
                            <p aria-live="polite">
                                <span className="block text-sm text-muted-foreground">
                                    Price
                                </span>
                                <strong className="text-xl font-bold tabular-nums">
                                    {variant?.price.text}
                                </strong>
                            </p>
                            <Button
                                type="button"
                                className="min-w-32"
                                disabled={!variant}
                                onClick={() => variant && decide(variant)}
                            >
                                Done
                            </Button>
                        </>
                    )
                }
            />
            <EraseQuestion {...erasing.question} />
        </>
    );
}
