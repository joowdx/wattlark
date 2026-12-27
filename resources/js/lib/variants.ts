// What can be picked of an item with variants, option by option (025 R9). The app decides the same in
// sale/Variants.kt, and both are tested over tests/fixtures/variants.json.

export type OptionValue = { id: string; name: string };

export type FamilyOption = { id: string; name: string; values: OptionValue[] };

/** An item with variants: what can be picked of it, in the owner's order. */
export type Family = { id: string; name: string; options: FamilyOption[] };

/** A variant on sale; `values` has the id of one value of each option, in their order. */
export type Variant = {
    id: string;
    values: string[];
    price_minor: number;
    /** Products only. */
    on_hand: number | null;
};

/** The id of the picked value of each option; null where nothing is picked yet. */
export type Picked = (string | null)[];

export type WhyNot = 'not_sold' | 'not_with' | 'none_on_hand';

/** One value to tap. */
export type ValueTile = {
    value: OptionValue;
    /** The lowest it can cost with what is picked; null when no variant has it. */
    price_minor: number | null;
    /** The other options are picked, so the price and the units are those of one variant. */
    exact: boolean;
    on_hand: number | null;
    /** Why it cannot be tapped; null when it can. */
    why: WhyNot | null;
    /** The names of the picked values that it is not sold with. */
    not_with: string[];
};

/** One value of each option in every way, in the owner's order. */
export const combinations = <T>(options: T[][]): T[][] =>
    options.reduce<T[][]>(
        (before, values) =>
            before.flatMap((of) => values.map((value) => [...of, value])),
        [[]],
    );

/** The variant that has all the picked values; none while one is missing. */
export const pickedVariant = <T extends Variant>(
    variants: T[],
    picked: Picked,
): T | undefined =>
    variants.find(({ values }) => values.every((id, at) => id === picked[at]));

/** The tiles of each option, in the owner's order. */
export const valueTiles = (
    options: FamilyOption[],
    variants: Variant[],
    picked: Picked,
): ValueTile[][] =>
    options.map(({ values }, at) => {
        const others = pickedBeside(options, picked, at);

        return values.map((value) =>
            tile(
                value,
                variants.filter(({ values }) => values[at] === value.id),
                others,
                others.length === options.length - 1,
            ),
        );
    });

type PickedValue = { at: number; value: OptionValue };

const pickedBeside = (
    options: FamilyOption[],
    picked: Picked,
    at: number,
): PickedValue[] =>
    options.flatMap(({ values }, other) => {
        const value = values.find(({ id }) => id === picked[other]);

        return value && other !== at ? [{ at: other, value }] : [];
    });

/** The tile of `value`, which `having` are the variants of. */
function tile(
    value: OptionValue,
    having: Variant[],
    others: PickedValue[],
    complete: boolean,
): ValueTile {
    const left = having.filter((variant) =>
        others.every((other) => goesWith(variant, other)),
    );

    if (left.length === 0) {
        const sold = having.length > 0;

        return {
            value,
            price_minor: null,
            exact: false,
            on_hand: null,
            why: sold ? 'not_with' : 'not_sold',
            not_with: sold ? inTheWay(having, others) : [],
        };
    }

    return {
        value,
        price_minor: Math.min(...left.map(({ price_minor }) => price_minor)),
        exact: complete,
        on_hand: complete ? left[0].on_hand : null,
        why: left.every(({ on_hand }) => on_hand !== null && on_hand <= 0)
            ? 'none_on_hand'
            : null,
        not_with: [],
    };
}

const goesWith = ({ values }: Variant, { at, value }: PickedValue) =>
    values[at] === value.id;

/** The picked values that no variant of `having` has; all of them when only together they are too much. */
function inTheWay(having: Variant[], others: PickedValue[]): string[] {
    const alone = others.filter(
        (other) => !having.some((variant) => goesWith(variant, other)),
    );

    return (alone.length > 0 ? alone : others).map(({ value }) => value.name);
}
