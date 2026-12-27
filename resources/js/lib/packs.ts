import type { Pack } from '@/types';

// What a product comes in, such as a jug of 4,000 ml. Packs are only typed and shown: units are
// what is sent and stored (027 research R8).

/** The most units that one entry of the stock may have. */
export const MOST_UNITS = 10_000_000;

const grouped = (units: number) => units.toLocaleString('en-US');

/** `Jugs` or `Boxes`: what the field for packs is called, without its capital. */
export const manyOf = ({ name }: Pack) =>
    /(s|x|z|ch|sh)$/i.test(name) ? `${name}es` : `${name}s`;

/** `5,500 ml`, with a true minus sign below zero. */
export const amountText = (units: number, unit: string | null) =>
    [`${units < 0 ? '−' : ''}${grouped(Math.abs(units))}`, unit]
        .filter(Boolean)
        .join(' ');

/** `1 jug and 1,500 ml`. Null below one whole pack, where the units say it all. */
export function packsText(
    units: number,
    unit: string | null,
    pack: Pack | null,
): string | null {
    if (!pack || units < pack.units) {
        return null;
    }

    const packs = Math.floor(units / pack.units);
    const rest = units % pack.units;
    const whole = `${grouped(packs)} ${packs === 1 ? pack.name : manyOf(pack)}`;

    return rest === 0 ? whole : `${whole} and ${amountText(rest, unit)}`;
}

/** The units that two typed fields make. Null when both are empty or one is not a whole number. */
export function together(
    pack: Pick<Pack, 'units'>,
    packs: string,
    units: string,
): number | null {
    const typed = [packs.trim(), units.trim()];

    if (typed.join('') === '' || typed.some((text) => /\D/.test(text))) {
        return null;
    }

    return Number(typed[0]) * pack.units + Number(typed[1]);
}

/** What is typed for a product, of which `packs` counts only when it has a pack. */
export type TypedUnits = { packs: string; units: string };

export const NOTHING_TYPED: TypedUnits = { packs: '', units: '' };

/** The units to send. Null when nothing is typed, or something that is not a whole number. */
export const typedUnits = (pack: Pack | null, typed: TypedUnits) =>
    pack
        ? together(pack, typed.packs, typed.units)
        : together({ units: 1 }, '', typed.units);

/** The pack in the form of a product, as typed. */
export type DraftPack = { name: string; units: string };

export const draftPack = (pack: Pack | null | undefined): DraftPack => ({
    name: pack?.name ?? '',
    units: pack ? String(pack.units) : '',
});

/** Null for a product without a pack. What is half typed is sent, and refused. */
export function sentPack({ name, units }: DraftPack): Pack | null {
    const typed = units.trim();

    return name.trim() === '' && typed === ''
        ? null
        : {
              name: name.trim(),
              units: /^\d{1,9}$/.test(typed) ? Number(typed) : 0,
          };
}

/** `Comes in: jug of 4,000 ml`. */
export const comesInText = ({ name, units }: Pack, unit: string | null) =>
    `Comes in: ${name} of ${amountText(units, unit)}`;

/** `1 jug is 4,000 ml`. */
export const packIsText = ({ name, units }: Pack, unit: string | null) =>
    `1 ${name} is ${amountText(units, unit)}`;
