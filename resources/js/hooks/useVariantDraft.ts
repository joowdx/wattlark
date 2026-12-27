import { useState } from 'react';
import {
    cellOf,
    errorsByKey,
    newOption,
    rowsOf,
    sentVariants,
    storedCells,
    storedOptions,
} from '@/lib/variantDraft';
import type {
    Cell,
    Combination,
    DraftOption,
    Errors,
    NotFor,
} from '@/lib/variantDraft';
import type { Family } from '@/lib/variants';
import type { CatalogueItem } from '@/types';

export type VariantDraft = ReturnType<typeof useVariantDraft>;

/**
 * The variants of an item while its form is open. `stored` are its rows as they are: its variants,
 * the item itself when it has none, or nothing for a new one.
 */
export function useVariantDraft(
    stored: CatalogueItem[],
    family: Family | undefined,
    {
        can,
        isProduct,
        priced,
    }: {
        can: boolean;
        isProduct: boolean;
        /** Not of a product that is not sold (027 AS3-1). */
        priced: boolean;
    },
) {
    const [wanted, setOn] = useState(family !== undefined);
    const [options, setOptions] = useState(() => storedOptions(family, stored));
    const [cells] = useState(() => storedCells(stored));
    const [typed, setTyped] = useState<Record<string, Partial<Cell>>>({});
    const [notFor, setNotFor] = useState<NotFor>(stored[0]?.not_for ?? {});
    const [sent, setSent] = useState<DraftOption[]>([]);
    const on = can && wanted;
    const cell = (combination: Combination) =>
        cellOf(combination, options, cells, typed);

    return {
        can,
        on,
        isProduct,
        priced,
        /** One of them was sold, so the item keeps having variants. */
        locked: family !== undefined && stored.some((i) => i.was_sold),
        /** What it has been until now goes on as one of the variants. */
        asksPresent: stored.some((i) => i.in_use),
        options,
        notFor,
        cell,
        /** None for an item without them. */
        rows: on ? rowsOf(options, cell) : [],
        turn: (next: boolean) => {
            setOn(next);

            if (next && options.length === 0) {
                setOptions([newOption()]);
            }
        },
        setOptions,
        setNotFor,
        setCells: (changes: Record<string, Partial<Cell>>) =>
            setTyped((now) => ({
                ...now,
                ...Object.fromEntries(
                    Object.entries(changes).map(([key, to]) => [
                        key,
                        { ...now[key], ...to },
                    ]),
                ),
            })),
        /** What the overlay compares before it closes. */
        held: JSON.stringify([options, typed, notFor]),
        /** What is sent of it, with the add-ons that the item offers. */
        body: (addOns: string[]) => {
            if (on) {
                return {
                    variants: sentVariants(
                        options,
                        cell,
                        { isProduct, priced },
                        addOns,
                        notFor,
                    ),
                };
            }

            return family ? { variants: null } : {};
        },
        onRefused: () => setSent(options),
        errorsOf: (errors: Errors) => errorsByKey(errors, sent),
    };
}
