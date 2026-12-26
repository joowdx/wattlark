import { PlusIcon } from 'lucide-react';
import { Button } from '@/components/ui/button';
import {
    Field as FieldRow,
    FieldDescription,
    FieldError,
    FieldLabel,
} from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import OptionFields from '@/components/variants/OptionFields';
import VariantTable from '@/components/variants/VariantTable';
import { useFocusOnceDrawn } from '@/hooks/useFocusOnceDrawn';
import type { VariantDraft } from '@/hooks/useVariantDraft';
import { MOST_OPTIONS, newOption } from '@/lib/variantDraft';
import type { DraftOption, Errors } from '@/lib/variantDraft';

/** The switch, the options with their values, and the table of all variants (025 US1, US4). */
export default function VariantFields({
    id,
    draft,
    errors,
}: {
    id: string;
    draft: VariantDraft;
    errors: Errors;
}) {
    const focusOn = useFocusOnceDrawn();
    const { on, options, setOptions } = draft;
    const own = draft.errorsOf(errors);
    const change = (of: DraftOption, to: Partial<DraftOption>) =>
        setOptions((now) =>
            now.map((o) => (o.key === of.key ? { ...o, ...to } : o)),
        );
    const add = () => {
        const option = newOption();
        focusOn(`${id}-option-${option.key}`);
        setOptions([...options, option]);
    };
    const remove = (gone: DraftOption) => {
        focusOn(`${id}-add-option`);
        setOptions(options.filter((o) => o !== gone));
    };

    return (
        <>
            <OnSwitch id={`${id}-variants`} draft={draft} error={own.switch} />
            {on && (
                <>
                    <input type="hidden" name="variants" value={draft.held} />
                    {options.map((option, at) => (
                        <OptionFields
                            key={option.key}
                            id={id}
                            of={option}
                            at={at}
                            asksPresent={draft.asksPresent && !option.id}
                            errors={own}
                            onChange={(to) => change(option, to)}
                            onRemove={
                                options.length > 1 && !option.kept
                                    ? () => remove(option)
                                    : undefined
                            }
                        />
                    ))}
                    {options.length < MOST_OPTIONS && (
                        <Button
                            id={`${id}-add-option`}
                            type="button"
                            variant="outline"
                            className="self-start"
                            onClick={add}
                        >
                            <PlusIcon data-icon="inline-start" />
                            Add another option
                        </Button>
                    )}
                    <VariantTable id={id} draft={draft} errors={own} />
                </>
            )}
        </>
    );
}

function OnSwitch({
    id,
    draft: { on, locked, isProduct, priced, turn },
    error,
}: {
    id: string;
    draft: VariantDraft;
    error?: string;
}) {
    const kinds = isProduct
        ? `It comes in sizes, colours or types, each with its own ${priced ? 'price and stock' : 'stock'}.`
        : 'It comes in types, sizes or colours, each with its own price.';

    return (
        <div>
            <FieldRow
                orientation="horizontal"
                data-invalid={error ? true : undefined}
            >
                <FieldLabel
                    htmlFor={id}
                    className="min-h-11 flex-1 items-center"
                >
                    Variants
                </FieldLabel>
                <Switch
                    id={id}
                    checked={on}
                    disabled={locked}
                    onCheckedChange={turn}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={
                        error ? `${id}-error ${id}-hint` : `${id}-hint`
                    }
                />
            </FieldRow>
            <FieldDescription id={`${id}-hint`}>
                {locked
                    ? 'Stays on, because its variants were sold. Retire the ones you no longer sell.'
                    : kinds}
            </FieldDescription>
            <FieldError id={`${id}-error`} className="font-semibold">
                {error}
            </FieldError>
        </div>
    );
}
