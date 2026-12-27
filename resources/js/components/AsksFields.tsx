import Field from '@/components/Field';
import { FieldDescription } from '@/components/ui/field';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { ASKS, canAsk } from '@/lib/asks';
import type { Asked, Asks, ItemKind } from '@/types';

/** What the sales of an item ask for (021 US1). */
export default function AsksFields({
    id,
    kind,
    asked,
    onChange,
    errors,
}: {
    id: string;
    kind: ItemKind;
    asked: Asked;
    onChange: (asked: Asked) => void;
    errors: Partial<Record<string, string>>;
}) {
    if (!canAsk(kind)) {
        return (
            <FieldDescription>
                {kind === 'product'
                    ? 'Nothing is asked for a product.'
                    : 'A package asks for what its items ask for.'}
            </FieldDescription>
        );
    }

    return (
        <>
            <AsksChoice
                id={`${id}-asks-photo`}
                name="asks_photo"
                label="Photo"
                hint="The tablet asks for a photo when this is sold."
                value={asked.asks_photo}
                onPick={(asks_photo) => onChange({ ...asked, asks_photo })}
                error={errors.asks_photo}
            />
            <AsksChoice
                id={`${id}-asks-name`}
                name="asks_name"
                label="Name on the bag"
                hint="One name is asked for the whole sale."
                value={asked.asks_name}
                onPick={(asks_name) => onChange({ ...asked, asks_name })}
                error={errors.asks_name}
            />
        </>
    );
}

function AsksChoice({
    id,
    name,
    label,
    hint,
    value,
    onPick,
    error,
}: {
    id: string;
    name: string;
    label: string;
    hint: string;
    value: Asks;
    onPick: (asks: Asks) => void;
    error?: string;
}) {
    return (
        <Field id={id} label={label} hint={hint} error={error}>
            <input type="hidden" name={name} value={value} />
            <ToggleGroup
                id={id}
                type="single"
                variant="outline"
                aria-label={label}
                aria-describedby={
                    error ? `${id}-error ${id}-hint` : `${id}-hint`
                }
                value={value}
                // Pressing the one that is on gives nothing: one is always on.
                onValueChange={(next) => next && onPick(next as Asks)}
            >
                {ASKS.map((a) => (
                    <ToggleGroupItem
                        key={a.value}
                        value={a.value}
                        className="min-h-11 px-4 data-[state=on]:bg-primary data-[state=on]:text-primary-foreground phone:px-3"
                    >
                        {a.label}
                    </ToggleGroupItem>
                ))}
            </ToggleGroup>
        </Field>
    );
}
