import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';

export type ChoiceOption = { value: string | number; label: ReactNode };

/** Radix gives the empty value to its placeholder, so an option of '' goes by this instead. */
const EMPTY = '__empty__';
const toItem = (v: string) => (v === '' ? EMPTY : v);
const fromItem = (v: string) => (v === EMPTY ? '' : v);

/**
 * The shadcn Select, sent with its form as `name` like a native select: a hidden input carries
 * the value, '' included. Uncontrolled with `defaultValue` (the first option when none, as a
 * native select), or controlled with `value` and `onValueChange`. A form reset puts it back.
 */
export default function Choice({
    id,
    name,
    options,
    defaultValue,
    value,
    onValueChange,
    className,
    disabled,
    'aria-invalid': invalid,
    'aria-describedby': describedBy,
}: {
    id: string;
    name?: string;
    options: ChoiceOption[];
    defaultValue?: string | number | null;
    value?: string;
    onValueChange?: (value: string) => void;
    className?: string;
    disabled?: boolean;
    'aria-invalid'?: boolean;
    'aria-describedby'?: string;
}) {
    const initial = String(defaultValue ?? options[0]?.value ?? '');
    const [inner, setInner] = useState(initial);
    const current = value ?? inner;
    const hidden = useRef<HTMLInputElement>(null);

    useEffect(() => {
        const form = hidden.current?.form;

        if (!form || value !== undefined) {
            return;
        }

        const reset = () => setInner(initial);
        form.addEventListener('reset', reset);

        return () => form.removeEventListener('reset', reset);
    }, [initial, value]);

    return (
        <>
            <Select
                value={toItem(current)}
                onValueChange={(v) => {
                    const next = fromItem(v);

                    if (value === undefined) {
                        setInner(next);
                    }

                    onValueChange?.(next);
                }}
                disabled={disabled}
            >
                <SelectTrigger
                    id={id}
                    className={className}
                    aria-invalid={invalid}
                    aria-describedby={describedBy}
                >
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {options.map((o) => (
                        <SelectItem
                            key={String(o.value)}
                            value={toItem(String(o.value))}
                        >
                            {o.label}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
            {name && (
                <input ref={hidden} type="hidden" name={name} value={current} />
            )}
        </>
    );
}
