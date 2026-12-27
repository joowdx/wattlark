import type { VariantRow } from '@/lib/usesForm';
import { combinations } from '@/lib/variants';
import type { Family } from '@/lib/variants';
import type { CatalogueItem, UsedBy } from '@/types';

// What the form of an item holds of its variants while it is typed in, and what is sent of it
// (025 contracts/owner-web.md). The server says what is wrong; here it is put beside its field.

/** The key of what is stored is its id. */
export type DraftValue = {
    key: string;
    id: string | null;
    name: string;
    /** One of its variants was sold, so it cannot be removed. */
    kept?: boolean;
};

export type DraftOption = {
    key: string;
    id: string | null;
    name: string;
    values: DraftValue[];
    kept?: boolean;
    /** Of a new option: the key of the value that the present variants have. */
    present?: string;
};

/** What is typed for one variant. */
export type Cell = {
    on: boolean;
    price: string;
    opening: string;
    low_stock: string;
    /** What is on the shelf, of a product that is there already. */
    on_hand?: number | null;
    /** The item was this one until now. */
    before?: boolean;
    /** What stops using it when it is turned off; none of one that is off already (027 AS1-6). */
    used_by?: UsedBy[];
};

export type Combination = { key: string; values: DraftValue[] };

/** The values that an add-on is not for, by the id of the add-on. */
export type NotFor = Record<string, string[]>;

export type Errors = Partial<Record<string, string>>;

export const MOST_OPTIONS = 3;
export const MOST_VARIANTS = 100;

let last = 0;
const newKey = () => `new-${++last}`;

export const newValue = (name: string): DraftValue => ({
    key: newKey(),
    id: null,
    name,
});

export const newOption = (): DraftOption => ({
    key: newKey(),
    id: null,
    name: '',
    values: [],
});

const keyOf = (values: string[]) => values.join('+');

export const nameOf = ({ values }: Combination) =>
    values.map(({ name }) => name.trim()).join(', ');

export const howMany = (options: DraftOption[]) =>
    options.reduce((n, { values }) => n * values.length, 1);

/** The combinations of the values; none while there are too many to list. */
export function combined(options: DraftOption[]): Combination[] {
    if (options.length === 0 || howMany(options) > MOST_VARIANTS) {
        return [];
    }

    return combinations(options.map(({ values }) => values)).map((values) => ({
        key: keyOf(values.map(({ key }) => key)),
        values,
    }));
}

/** The options of an item as they are stored. */
export const storedOptions = (
    family: Family | undefined,
    variants: CatalogueItem[],
): DraftOption[] => {
    const sold = variants.filter(({ was_sold }) => was_sold);

    return (family?.options ?? []).map(({ id, name, values }) => ({
        key: id,
        id,
        name,
        kept: sold.length > 0,
        values: values.map((value) => ({
            ...value,
            key: value.id,
            kept: sold.some((variant) => variant.values?.includes(value.id)),
        })),
    }));
};

/** Of a stored variant, by its values; of an item without variants, empty. */
export const storedKey = ({ values }: Pick<CatalogueItem, 'values'>) =>
    keyOf(values ?? []);

/**
 * The variants in the order in which they are sent, for what is set for each elsewhere in the
 * form (027 AS1-3).
 */
export const rowsOf = (
    options: DraftOption[],
    cell: (combination: Combination) => Cell,
): VariantRow[] =>
    combined(options).map((combination) => ({
        key: combination.key,
        name: nameOf(combination),
        like: keyOf(combination.values.flatMap(({ id }) => id ?? [])),
        off: !cell(combination).on,
    }));

/** What is stored of each variant, by its values; of an item without variants, by none. */
export const storedCells = (variants: CatalogueItem[]): Record<string, Cell> =>
    Object.fromEntries(
        variants.map((item) => {
            const on = item.active || !!item.retired_with_item;

            return [
                storedKey(item),
                {
                    on,
                    price: item.price
                        ? (item.price.minor / 100).toFixed(2)
                        : '',
                    opening: '0',
                    low_stock: item.low_stock?.toString() ?? '',
                    on_hand: item.on_hand,
                    before: true,
                    used_by: on ? item.used_by : [],
                },
            ];
        }),
    );

/** Whether it has of each new option the value that the present variants have. */
const goesOn = ({ values }: Combination, options: DraftOption[]) =>
    options.every(
        (option, at) => option.id || option.present === values[at].key,
    );

/**
 * The key of the stored variant that a combination was before: the first with its stored values,
 * which is the one that the server keeps when an option goes.
 */
function placeBefore(
    combination: Combination,
    options: DraftOption[],
    stored: Record<string, Cell>,
): string | undefined {
    const had = combination.values.filter((_, at) => options[at].id);

    return goesOn(combination, options)
        ? Object.keys(stored).find((key) => {
              const has = key.split('+');

              return had.every((value) => has.includes(value.key));
          })
        : undefined;
}

type Typed = Record<string, Partial<Cell>>;

/** The price typed for it, or before its last options were there. */
function typedPrice({ values }: Combination, typed: Typed): string {
    const keys = values.map(({ key }) => key);
    const prices = keys.map(
        (_, at) => typed[keyOf(keys.slice(0, keys.length - at))]?.price,
    );

    return prices.find((price) => price !== undefined) ?? '';
}

export function cellOf(
    combination: Combination,
    options: DraftOption[],
    stored: Record<string, Cell>,
    typed: Typed,
): Cell {
    const { values } = combination;
    const before = placeBefore(combination, options, stored);
    // All its values were there, and it was not: it was never on.
    const neverOn =
        before === undefined &&
        goesOn(combination, options) &&
        options.some(({ id }) => id) &&
        values.every((value, at) => value.id || !options[at].id);

    return {
        ...(before === undefined
            ? {
                  on: !neverOn,
                  price: typedPrice(combination, typed),
                  opening: '0',
                  low_stock: '',
              }
            : { ...stored[before], ...typed[before] }),
        ...typed[combination.key],
    };
}

/** From `12.50` to 1250; null when it is no price. */
export const minorOf = (typed: string) =>
    /^\d+(\.\d{1,2})?$/.test(typed.trim())
        ? Math.round(Number(typed) * 100)
        : null;

const place = (keyed: { key: string }[], key?: string) => {
    const at = keyed.findIndex((one) => one.key === key);

    return at < 0 ? null : at + 1;
};

/** The body of `variants`, whose places are from 1. */
export function sentVariants(
    options: DraftOption[],
    cell: (combination: Combination) => Cell,
    { isProduct, priced }: { isProduct: boolean; priced: boolean },
    addOns: string[],
    notFor: NotFor,
) {
    return {
        options: options.map(({ id, name, values }) => ({
            id,
            name,
            values: values.map((value) => ({ id: value.id, name: value.name })),
        })),
        variants: combined(options).map((combination) => {
            const { on, price, opening, low_stock, before } = cell(combination);

            return {
                values: combination.values.map(({ key }, at) =>
                    place(options[at].values, key)!,
                ),
                on,
                price_minor: priced ? minorOf(price) : null,
                ...(isProduct && { low_stock: low_stock.trim() || null }),
                ...(isProduct && !before && { opening: opening.trim() || '0' }),
            };
        }),
        present: options
            .filter(({ id }) => !id)
            .map(({ values, present }) => place(values, present)),
        not_for: addOns.flatMap((add_on) =>
            options.flatMap(({ values }, at) =>
                values.flatMap(({ key }, value) =>
                    notFor[add_on]?.includes(key)
                        ? [{ add_on, option: at + 1, value: value + 1 }]
                        : [],
                ),
            ),
        ),
    };
}

/**
 * The server counts what it was sent; these are the same messages by the key of what each is
 * about, which stays when it is moved: `value-…`, `price_minor-…`.
 */
export function errorsByKey(errors: Errors, sent: DraftOption[]): Errors {
    const rows = combined(sent);
    const keyed = Object.entries(errors).flatMap(([field, message]) => {
        const [root, list, at, what, of] = field.split('.');

        if (root !== 'variants') {
            return [];
        }

        const option = sent[Number(at)];

        if (list === 'present') {
            return sent
                .filter(
                    ({ id, values, present }) => !id && !place(values, present),
                )
                .map(({ key }) => [`present-${key}`, message]);
        }

        if (list === 'variants' && what) {
            return [[`${what}-${rows[Number(at)]?.key}`, message]];
        }

        if (list === 'options' && what) {
            const about =
                of === undefined ? option : option?.values[Number(of)];

            return [
                [`${of === undefined ? what : 'value'}-${about?.key}`, message],
            ];
        }

        return [[list ? 'variants' : 'switch', message]];
    });

    return Object.fromEntries(keyed);
}
