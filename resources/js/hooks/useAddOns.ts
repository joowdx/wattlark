import { useState } from 'react';
import type { AddOnsOf } from '@/lib/addOns';

/** The add-ons of the single items of a sale, also of those that were removed and may come back. */
export function useAddOns() {
    const [taken, setTaken] = useState<Partial<Record<number, AddOnsOf>>>({});

    return {
        /** Those of the single item with the number `unit`. */
        of: (unit: number): AddOnsOf => taken[unit] ?? {},
        /** `has` is how many of the add-on `id` each of the units has. */
        set: (units: number[], id: string, has: number[]) =>
            setTaken((now) => ({
                ...now,
                ...Object.fromEntries(
                    units.map((unit, i) => [
                        unit,
                        { ...now[unit], [id]: has[i] },
                    ]),
                ),
            })),
    };
}
