// What the form with Variants holds while it is typed in, and what is wrong with it.
import { combinations } from './data';
import type { Option, Thing, Variant } from './data';

export type DraftValue = { key: number; name: string; /** It has a variant that was sold. */ kept?: boolean };
export type DraftOption = { key: number; name: string; values: DraftValue[]; /** Of a new option: the value that the present ones have. */ present?: number; kept?: boolean };
export type Cell = { on: boolean; price: string; units: string; low: string; /** What is on the shelf now, of one that was there before. */ onHand?: number; before?: boolean };
export type Errors = Record<string, string>;

let last = 0;
export const key = () => ++last;
export const newOption = (name = '', values: string[] = []): DraftOption => ({ key: key(), name, values: values.map((v) => ({ key: key(), name: v })) });

const text = (minor: number | null) => (minor === null ? '' : (minor / 100).toFixed(2));
export const minor = (typed: string) => (/^\d+(\.\d{1,2})?$/.test(typed.trim()) ? Math.round(Number(typed) * 100) : null);

export type Combination = { id: string; values: DraftValue[] };
export const combined = (options: DraftOption[]): Combination[] => (options.length && options.every((o) => o.values.length) ? combinations(options.map((o) => o.values)).map((values) => ({ id: values.map((v) => v.key).join('-'), values })) : []);
export const howMany = (options: DraftOption[]) => options.reduce((n, o) => n * o.values.length, options.length ? 1 : 0);

/** The options and the variants of an item as it is now; one without variants has a single cell, under ''. */
export function starting(of?: Thing): { options: DraftOption[]; cells: Record<string, Cell> } {
    const cell = (v: Pick<Variant, 'on' | 'price' | 'low'> & { onHand?: number }): Cell => ({ on: v.on, price: text(v.price), units: '0', low: v.low?.toString() ?? '', onHand: v.onHand, before: true });

    if (!of?.options) {
        return { options: [], cells: of?.sold ? { '': cell({ on: true, price: of.price, low: of.low ?? null, onHand: of.onHand }) } : {} };
    }

    const options = of.options.map((o) => ({ ...newOption(o.name, o.values), kept: of.sold })).map((o) => ({ ...o, values: o.values.map((v) => ({ ...v, kept: of.sold })) }));
    const keyOf = (v: Variant) => v.values.map((name, i) => options[i].values.find((x) => x.name === name)!.key).join('-');

    return { options, cells: Object.fromEntries(of.variants!.map((v) => [keyOf(v), cell({ ...v, onHand: of.kind === 'product' ? v.onHand : undefined })])) };
}

/** Where a combination was before: its place without the new options, if it has the values that the present ones have. */
export function beforeOf({ values }: Combination, options: DraftOption[]): string | undefined {
    return options.every((o, i) => o.kept || o.present === values[i].key) ? values.filter((_, i) => options[i].kept).map((v) => v.key).join('-') : undefined;
}

const wrongName = (name: string) => (name.trim().length < 1 || name.trim().length > 20 ? 'Type a name of 1 to 20 characters.' : undefined);
const twice = (all: { key: number; name: string }[], at: number) => (all.slice(0, at).some((o) => o.name.trim().toLowerCase() === all[at].name.trim().toLowerCase()) ? `${all[at].name.trim()} is there twice.` : undefined);

/** Everything that keeps the form from being saved, under the id of the field it is beside. */
export function check(options: DraftOption[], cellOf: (c: Combination) => Cell, asksPresent: boolean): Errors {
    const errors: Errors = {};
    const say = (id: string, message?: string) => message && (errors[id] ??= message);

    if (!options.length) {
        say('variants', 'An item has one to three options.');
    }

    options.forEach((o, at) => {
        say(`option-${o.key}`, wrongName(o.name) ?? twice(options, at));
        o.values.forEach((v, i) => say(`value-${v.key}`, wrongName(v.name) ?? twice(o.values, i)));
        say(`add-${o.key}`, o.values.length < 1 || o.values.length > 20 ? 'Type 1 to 20 values.' : undefined);
        say(`present-${o.key}`, asksPresent && !o.kept && o.values.length && !o.values.some((v) => v.key === o.present) ? 'Say which one it has been until now.' : undefined);
    });

    const n = howMany(options);

    if (n > 100) {
        say('variants', `That makes ${n} variants. At most 100 are possible.`);

        return errors;
    }

    const rows = combined(options);

    if (rows.length && !rows.some((c) => cellOf(c).on)) {
        say('variants', 'Leave at least one variant on. To stop selling all, retire the item.');
    }

    rows.forEach((c) => say(`price-${c.id}`, cellOf(c).on && minor(cellOf(c).price) === null ? 'Type a price, or turn it off.' : undefined));

    return errors;
}

export const saved = (options: DraftOption[], cellOf: (c: Combination) => Cell): { options: Option[]; variants: Variant[] } => ({
    options: options.map((o) => ({ name: o.name.trim(), values: o.values.map((v) => v.name.trim()) })),
    variants: combined(options).map((c) => {
        const cell = cellOf(c);

        return { values: c.values.map((v) => v.name.trim()), on: cell.on, price: minor(cell.price), onHand: cell.onHand ?? (Number.parseInt(cell.units, 10) || 0), low: cell.low.trim() ? Number.parseInt(cell.low, 10) : null };
    }),
});
