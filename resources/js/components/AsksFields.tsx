import Field from '@/components/Field';
import {
    Field as FieldRow,
    FieldDescription,
    FieldError,
    FieldLabel,
} from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { ASKS, canAsk } from '@/lib/asks';
import type { Asked, Asks, ItemKind } from '@/types';

/** What the sales of an item ask for, and whether the queue follows them (021 US1). */
export default function AsksFields({
    id,
    kind,
    asked,
    wasTracked,
    onChange,
    errors,
}: {
    id: string;
    kind: ItemKind;
    asked: Asked;
    /** Whether the saved item is tracked: turning that off leaves orders in the queue. */
    wasTracked: boolean;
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
            {kind === 'service' && (
                <TrackedSwitch
                    id={`${id}-tracked`}
                    on={asked.tracked}
                    was={wasTracked}
                    onSwitch={(tracked) => onChange({ ...asked, tracked })}
                    error={errors.tracked}
                />
            )}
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

function TrackedSwitch({
    id,
    on,
    was,
    onSwitch,
    error,
}: {
    id: string;
    on: boolean;
    was: boolean;
    onSwitch: (on: boolean) => void;
    error?: string;
}) {
    return (
        <div>
            <input type="hidden" name="tracked" value={on ? '1' : '0'} />
            <FieldRow
                orientation="horizontal"
                data-invalid={error ? true : undefined}
            >
                <FieldLabel
                    htmlFor={id}
                    className="min-h-11 flex-1 items-center"
                >
                    Track in Queue
                </FieldLabel>
                <Switch
                    id={id}
                    checked={on}
                    onCheckedChange={onSwitch}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={
                        error ? `${id}-error ${id}-hint` : `${id}-hint`
                    }
                />
            </FieldRow>
            <FieldDescription id={`${id}-hint`}>
                {was && !on
                    ? 'Orders already in the Queue stay until they are released.'
                    : 'Each sale of it is followed in the Queue until it is released.'}
            </FieldDescription>
            <FieldError id={`${id}-error`} className="font-semibold">
                {error}
            </FieldError>
        </div>
    );
}
