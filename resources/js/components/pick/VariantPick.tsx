import { useState } from 'react';
import type { ReactNode } from 'react';
import VariantDialog from '@/components/pick/VariantDialog';
import { pickedItem } from '@/lib/families';
import type { Family, Picked } from '@/lib/variants';
import type { CounterItem } from '@/types';

/** The variants of an item, to add one: the tap that picks the last value adds it (025 AS2-3). */
export default function VariantPick({
    onPick,
    ...of
}: {
    /** The button that opens it. */
    trigger: ReactNode;
    family: Family;
    variants: CounterItem[];
    currency: string;
    left: (variant: CounterItem) => number | null;
    fits: (variant: CounterItem) => boolean;
    onPick: (variant: CounterItem) => void;
}) {
    const [open, setOpen] = useState(false);
    const [picked, setPicked] = useState<Picked>([]);

    return (
        <VariantDialog
            {...of}
            open={open}
            onOpenChange={(now) => {
                setPicked([]);
                setOpen(now);
            }}
            picked={picked}
            onTap={(now) => {
                const variant = pickedItem(of.variants, now);
                setPicked(now);

                if (variant) {
                    onPick(variant);
                    setOpen(false);
                }
            }}
        />
    );
}
