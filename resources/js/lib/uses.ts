// What a sale uses beside what it sells (027 research R5, R6). What is sold can never be more than
// is on hand; what is used only warns.

export type Use = { item_id: string; amount: number };
/** A part or pick of a package that does not use this product there. */
export type LeftOut = { part: string; item_id: string };
export type User = { id: string; uses?: Use[]; left_out?: LeftOut[] };

type Taken = { item_id: string; quantity: number };
/** A line: its parts are what is in one package, its add-ons are for one piece each. */
export type UsingLine = Taken & { parts?: Taken[]; add_ons?: Taken[] };

export type Used = { by: string; product_id: string; units: number };
export type Units = Map<string, number>;
export type Short = { product_id: string; left: number };

const partsOf = ({ parts = [], quantity }: UsingLine) =>
    parts.map((part) => ({ ...part, quantity: part.quantity * quantity }));

/** What each product and item uses, once each, in the order of the sale. */
export function usedBy(items: User[], lines: UsingLine[]): Used[] {
    const known = new Map(items.map((item) => [item.id, item]));
    const used = new Map<string, Used>();
    const take = ({ item_id, quantity }: Taken, leftOut: LeftOut[] = []) => {
        for (const use of known.get(item_id)?.uses ?? []) {
            const left = leftOut.some(
                (out) => out.part === item_id && out.item_id === use.item_id,
            );

            if (left) {
                continue;
            }

            const key = `${item_id} ${use.item_id}`;
            const units = (used.get(key)?.units ?? 0) + use.amount * quantity;
            used.set(key, { by: item_id, product_id: use.item_id, units });
        }
    };

    for (const line of lines) {
        const leftOut = known.get(line.item_id)?.left_out;
        take(line);
        partsOf(line).forEach((part) => take(part, leftOut));
        line.add_ons?.forEach((addOn) => take(addOn));
    }

    return [...used.values()];
}

/** On hand less what the sale sells. Every limit asks only this. */
export function leftToSell(onHand: Units, lines: UsingLine[]): Units {
    const sold = lines.flatMap((line) => [
        line,
        ...partsOf(line),
        ...(line.add_ons ?? []),
    ]);

    return less(
        onHand,
        sold.map(({ item_id, quantity }) => [item_id, quantity]),
    );
}

/** What the cards show: left to sell, less what the sale uses. */
export const leftAfterUses = (toSell: Units, used: Used[]): Units =>
    less(
        toSell,
        used.map(({ product_id, units }) => [product_id, units]),
    );

/** Each product that the sale uses more of than is left, once, with what is left of it. */
export function shortOf(toSell: Units, used: Used[]): Short[] {
    const after = leftAfterUses(toSell, used);
    const products = new Set(used.map(({ product_id }) => product_id));

    return [...products]
        .filter((id) => (after.get(id) ?? 0) < 0)
        .map((id) => ({
            product_id: id,
            left: Math.max(0, toSell.get(id) ?? 0),
        }));
}

/** A product that is not in `units` has none to count, and stays out of it. */
function less(units: Units, taken: [string, number][]): Units {
    const after = new Map(units);

    for (const [id, quantity] of taken) {
        const left = after.get(id);

        if (left !== undefined) {
            after.set(id, left - quantity);
        }
    }

    return after;
}
