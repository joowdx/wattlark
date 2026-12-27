import { useState } from 'react';
import type { VariantDraft } from '@/hooks/useVariantDraft';
import { sentParts } from '@/lib/packages';
import type { DraftPart } from '@/lib/packages';
import { draftPack, sentPack } from '@/lib/packs';
import { draftUses, sentLeftOut, sentUses } from '@/lib/usesForm';
import type { DraftUse, VariantRow } from '@/lib/usesForm';
import { storedKey } from '@/lib/variantDraft';
import type { CatalogueItem, ItemKind } from '@/types';

export type Supplies = ReturnType<typeof useSupplies>;

/**
 * What an item uses, what a package leaves out and what a product comes in, while the form is
 * open (027). `stored` are its rows as they are: its variants, the item itself, or nothing.
 */
export function useSupplies(
    stored: CatalogueItem[],
    kind: ItemKind,
    variants: VariantDraft,
    parts: DraftPart[],
) {
    const [uses, setUses] = useState(() =>
        draftUses(stored.map((i) => ({ key: storedKey(i), uses: i.uses }))),
    );
    const [leftOut, setLeftOut] = useState(stored[0]?.left_out ?? []);
    const [pack, setPack] = useState(() => draftPack(stored[0]?.pack));
    const [sent, setSent] = useState<{
        uses: DraftUse[];
        variants: VariantRow[];
    }>({ uses: [], variants: [] });

    return {
        uses,
        setUses,
        /** What was refused: the server counts what it was sent. */
        sent,
        leftOut,
        setLeftOut,
        pack,
        setPack,
        body: () => {
            switch (kind) {
                case 'package':
                    return { left_out: sentLeftOut(leftOut, sentParts(parts)) };
                case 'product':
                    return { pack: sentPack(pack) };
                default:
                    return { uses: sentUses(uses, variants.rows) };
            }
        },
        onRefused: () => setSent({ uses, variants: variants.rows }),
    };
}
