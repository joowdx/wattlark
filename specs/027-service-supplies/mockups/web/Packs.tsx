import Field from '@/components/Field';
import { plural, units } from './data';
import type { Thing } from './data';

export type Typed = { packs: string; units: string };
export const NOTHING: Typed = { packs: '', units: '' };
export const isTyped = (t: Typed) =>
    t.packs.trim() !== '' || t.units.trim() !== '';
export const together = (of: Thing, t: Typed) =>
    (Number(t.packs) || 0) * (of.pack?.units ?? 0) + (Number(t.units) || 0);
const capital = (text: string) => text[0].toUpperCase() + text.slice(1);

/** Units, and for a product with a pack also packs, with what they make together (027 US6). */
export default function UnitsFields({
    of,
    label,
    value,
    error,
    onChange,
}: {
    of: Thing;
    label: string;
    value: Typed;
    error?: string;
    onChange: (value: Typed) => void;
}) {
    const single = {
        id: 'units',
        inputMode: 'numeric' as const,
        autoComplete: 'off',
        value: value.units,
        onChange: (e: { target: { value: string } }) =>
            onChange({ ...value, units: e.target.value }),
    };

    if (!of.pack) {
        return <Field {...single} label={label} error={error} />;
    }

    return (
        <div role="group" aria-label={label} className="flex flex-col gap-2">
            <p className="text-sm font-medium">{label}</p>
            <div className="grid grid-cols-2 items-start gap-3.5">
                <Field
                    id="packs"
                    label={capital(plural(of.pack.name))}
                    inputMode="numeric"
                    autoComplete="off"
                    value={value.packs}
                    onChange={(e) =>
                        onChange({ ...value, packs: e.target.value })
                    }
                />
                <Field {...single} label={of.unit} error={error} />
            </div>
            <p aria-live="polite" className="text-sm">
                {isTyped(value) ? (
                    <strong className="font-semibold">
                        Together {units(together(of, value), of)}
                    </strong>
                ) : (
                    <span className="text-muted-foreground">
                        1 {of.pack.name} is {units(of.pack.units, of)}
                    </span>
                )}
            </p>
        </div>
    );
}
