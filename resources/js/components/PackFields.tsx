import Field from '@/components/Field';
import {
    FieldDescription,
    FieldError,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { packIsText, sentPack } from '@/lib/packs';
import type { DraftPack } from '@/lib/packs';

/** What a delivery of a product comes in, such as a jug of 4,000 ml (027 AS6-1). */
export default function PackFields({
    id,
    pack,
    unit,
    onChange,
    error,
}: {
    id: string;
    pack: DraftPack;
    /** The product's unit, as it is in the form now. */
    unit: string;
    onChange: (pack: DraftPack) => void;
    error?: string;
}) {
    const typed = sentPack(pack);
    const refused = error && {
        'aria-invalid': true,
        'aria-describedby': `${id}-pack-error`,
    };

    return (
        <FieldSet className="min-w-0 gap-3">
            <FieldLegend variant="label" className="mb-0">
                Comes in
            </FieldLegend>
            <FieldDescription>
                What a delivery comes in. Leave it empty if you count only
                single units.
            </FieldDescription>
            <div className="grid grid-cols-2 items-start gap-5 phone:gap-3.5">
                <Field
                    id={`${id}-pack-name`}
                    label="Name"
                    aria-label="Name of the pack"
                    placeholder="Like jug"
                    autoComplete="off"
                    value={pack.name}
                    onChange={(e) =>
                        onChange({ ...pack, name: e.target.value })
                    }
                    {...refused}
                />
                <Field
                    id={`${id}-pack-units`}
                    label="How many in one"
                    placeholder="Like 4000"
                    inputMode="numeric"
                    autoComplete="off"
                    value={pack.units}
                    onChange={(e) =>
                        onChange({ ...pack, units: e.target.value })
                    }
                    {...refused}
                />
            </div>
            <FieldError id={`${id}-pack-error`} className="font-semibold">
                {error}
            </FieldError>
            {typed && typed.name !== '' && typed.units >= 2 && (
                <p className="text-sm wrap-anywhere">
                    {packIsText(typed, unit.trim() || null)}
                </p>
            )}
            {/* What is typed here counts for the question before the form is thrown away. */}
            <input type="hidden" name="pack" value={JSON.stringify(pack)} />
        </FieldSet>
    );
}
