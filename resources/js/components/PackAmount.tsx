import Field from '@/components/Field';
import { amountText, manyOf, packIsText, typedUnits } from '@/lib/packs';
import type { TypedUnits } from '@/lib/packs';
import type { Pack } from '@/types';

const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/**
 * How many units come in, go out or are counted. A product with a pack has a second field for the
 * packs, and says what the two make together (027 AS6-2).
 */
export default function PackAmount({
    id,
    label,
    unit,
    pack,
    value,
    onChange,
    error,
}: {
    id: string;
    /** `Units received`. */
    label: string;
    unit: string | null;
    pack: Pack | null;
    value: TypedUnits;
    onChange: (value: TypedUnits) => void;
    error?: string;
}) {
    const units = (called: string) => (
        <Field
            id={id}
            label={called}
            inputMode="numeric"
            autoComplete="off"
            value={value.units}
            onChange={(e) => onChange({ ...value, units: e.target.value })}
            error={error}
        />
    );

    if (!pack) {
        return units(label);
    }

    const together = typedUnits(pack, value);

    return (
        <div
            role="group"
            aria-labelledby={`${id}-label`}
            className="flex min-w-0 flex-col gap-2"
        >
            <p id={`${id}-label`} className="text-sm font-medium">
                {label}
            </p>
            <div className="grid grid-cols-2 items-start gap-3.5">
                <Field
                    id={`${id}-packs`}
                    label={capital(manyOf(pack))}
                    inputMode="numeric"
                    autoComplete="off"
                    value={value.packs}
                    onChange={(e) =>
                        onChange({ ...value, packs: e.target.value })
                    }
                />
                {units(unit ?? 'Units')}
            </div>
            <p aria-live="polite" className="text-sm">
                {together === null ? (
                    <span className="text-muted-foreground">
                        {packIsText(pack, unit)}
                    </span>
                ) : (
                    <strong className="font-semibold">
                        Together {amountText(together, unit)}
                    </strong>
                )}
            </p>
        </div>
    );
}
