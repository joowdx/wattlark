import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import {
    Field as FieldRow,
    FieldError,
    FieldLabel,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import ValueRow from '@/components/variants/ValueRow';
import { useFocusOnceDrawn } from '@/hooks/useFocusOnceDrawn';
import { newValue } from '@/lib/variantDraft';
import type { DraftOption, DraftValue, Errors } from '@/lib/variantDraft';

const LIKE = ['Like Size', 'Like Colour', 'Like Scent'];

/** One option: its name, its values in their order, and which of them the present variants have. */
export default function OptionFields({
    id,
    of,
    at,
    asksPresent,
    errors,
    onChange,
    onRemove,
}: {
    id: string;
    of: DraftOption;
    at: number;
    asksPresent: boolean;
    errors: Errors;
    onChange: (to: Partial<DraftOption>) => void;
    onRemove?: () => void;
}) {
    const focusOn = useFocusOnceDrawn();
    const [dragged, setDragged] = useState<number>();
    const [refused, setRefused] = useState<string>();
    const { values } = of;
    const one = of.name.trim().toLowerCase() || 'value';
    const adding = `${id}-values-${of.key}`;
    const rowId = ({ key }: DraftValue) => `${id}-value-${key}`;
    const move = (from: number, to: number) =>
        onChange({
            values: values.toSpliced(from, 1).toSpliced(to, 0, values[from]),
        });
    const remove = (gone: DraftValue) => {
        if (gone.kept) {
            setRefused(gone.key);

            return;
        }

        const next = values[values.indexOf(gone) + 1];
        focusOn(next ? `${rowId(next)}-remove` : adding);
        onChange({ values: values.filter((v) => v !== gone) });
    };

    return (
        <section
            aria-label={`Option ${at + 1}`}
            className="flex flex-col gap-4 rounded-lg border p-4 phone:p-3"
        >
            <div className="flex items-end gap-2">
                <Field
                    id={`${id}-option-${of.key}`}
                    label={`Option ${at + 1}`}
                    placeholder={LIKE[at]}
                    autoComplete="off"
                    value={of.name}
                    onChange={(e) => onChange({ name: e.target.value })}
                    error={errors[`name-${of.key}`]}
                    className="min-w-0 flex-1"
                />
                {onRemove && (
                    <Button
                        type="button"
                        variant="outline"
                        className="mb-0.5 min-h-11"
                        aria-label={`Remove option ${at + 1}`}
                        onClick={onRemove}
                    >
                        Remove
                    </Button>
                )}
            </div>
            <div className="flex flex-col gap-1.5">
                <FieldLabel htmlFor={adding}>Values</FieldLabel>
                <ul className="flex flex-col gap-2 empty:hidden">
                    {values.map((value, i) => (
                        <ValueRow
                            key={value.key}
                            id={rowId(value)}
                            label={`${of.name.trim() || 'Value'} ${i + 1}`}
                            value={value}
                            isFirst={i === 0}
                            isLast={i === values.length - 1}
                            error={
                                refused === value.key
                                    ? `${value.name} was sold already. Retire it instead.`
                                    : errors[`value-${value.key}`]
                            }
                            onRename={(name) => {
                                setRefused(undefined);
                                onChange({
                                    values: values.map((v) =>
                                        v === value ? { ...v, name } : v,
                                    ),
                                });
                            }}
                            onMove={(by) => {
                                // The button is off at the end of the list: the other one has the focus.
                                focusOn(
                                    `${rowId(value)}-${by < 0 ? 'up' : 'down'}`,
                                    `${rowId(value)}-${by < 0 ? 'down' : 'up'}`,
                                );
                                move(i, i + by);
                            }}
                            onRemove={() => remove(value)}
                            onDrag={(on) => setDragged(on ? i : undefined)}
                            onDragOver={() => {
                                if (dragged !== undefined && dragged !== i) {
                                    move(dragged, i);
                                    setDragged(i);
                                }
                            }}
                        />
                    ))}
                </ul>
                <AddValues
                    id={adding}
                    one={one}
                    error={errors[`values-${of.key}`]}
                    onAdd={(names) =>
                        onChange({
                            values: [...values, ...names.map(newValue)],
                        })
                    }
                />
            </div>
            {asksPresent && values.length > 0 && (
                <PresentValue
                    id={`${id}-present-${of.key}`}
                    of={of}
                    one={one}
                    error={errors[`present-${of.key}`]}
                    onChoose={(present) => onChange({ present })}
                />
            )}
        </section>
    );
}

/** Adds what is typed with Enter, a comma or the button, or when the field is left. */
function AddValues({
    id,
    one,
    error,
    onAdd,
}: {
    id: string;
    one: string;
    error?: string;
    onAdd: (names: string[]) => void;
}) {
    const [typed, setTyped] = useState('');
    const add = (text: string) => {
        const names = text.split(',').map((name) => name.trim());

        if (names.some(Boolean)) {
            onAdd(names.filter(Boolean));
        }

        setTyped('');
    };

    return (
        <FieldRow data-invalid={error ? true : undefined} className="gap-1.5">
            <div className="flex items-center gap-2">
                <Input
                    id={id}
                    placeholder={`Add a ${one}`}
                    autoComplete="off"
                    enterKeyHint="done"
                    value={typed}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={error ? `${id}-error` : undefined}
                    onChange={({ target: { value } }) =>
                        value.includes(',') ? add(value) : setTyped(value)
                    }
                    onKeyDown={(e) => {
                        if (e.key === 'Enter') {
                            e.preventDefault();
                            add(typed);
                        }
                    }}
                    onBlur={({ currentTarget, relatedTarget: next }) => {
                        // The button beside it adds by itself.
                        if (!currentTarget.parentElement?.contains(next)) {
                            add(typed);
                        }
                    }}
                    className="min-w-0 flex-1"
                />
                <Button
                    type="button"
                    variant="outline"
                    className="min-h-11"
                    aria-label={`Add the ${one}`}
                    disabled={!typed.trim()}
                    onClick={() => add(typed)}
                >
                    Add
                </Button>
            </div>
            <FieldError id={`${id}-error`} className="font-semibold">
                {error}
            </FieldError>
        </FieldRow>
    );
}

/** Which value an item that is in use has had until now (AS4-1, AS4-3). */
function PresentValue({
    id,
    of,
    one,
    error,
    onChoose,
}: {
    id: string;
    of: DraftOption;
    one: string;
    error?: string;
    onChoose: (key: string) => void;
}) {
    return (
        <Field
            id={id}
            label="Until now it was"
            hint="This one keeps the price, the stock and the past sales."
            error={error}
        >
            <Choice
                id={id}
                value={of.present ?? ''}
                placeholder={`Choose a ${one}`}
                onValueChange={onChoose}
                options={of.values.map(({ key, name }) => ({
                    value: key,
                    label: name,
                }))}
                aria-invalid={error ? true : undefined}
                aria-describedby={error ? `${id}-error` : `${id}-hint`}
            />
        </Field>
    );
}
