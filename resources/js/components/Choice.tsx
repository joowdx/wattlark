import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import SearchList from '@/components/SearchList';
import {
    Select,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';

export type ChoiceOption = {
    value: string | number;
    label: ReactNode;
    disabled?: boolean;
};

/** Radix gives the empty value to its placeholder, so an option of '' goes by this instead. */
const EMPTY = '__empty__';
const toItem = (v: string) => (v === '' ? EMPTY : v);
const fromItem = (v: string) => (v === EMPTY ? '' : v);

/**
 * The shadcn Select, sent with its form as `name` like a native select: a hidden input carries
 * the value, '' included. Uncontrolled with `defaultValue` (the first option when none, as a
 * native select), or controlled with `value` and `onValueChange`. A form reset puts it back.
 * `searchable` swaps the list for one searched by typing, for long lists.
 */
export default function Choice({
    id,
    name,
    options,
    defaultValue,
    value,
    onValueChange,
    placeholder,
    className,
    disabled,
    searchable,
    'aria-invalid': invalid,
    'aria-describedby': describedBy,
}: {
    id: string;
    name?: string;
    options: ChoiceOption[];
    defaultValue?: string | number | null;
    value?: string;
    onValueChange?: (value: string) => void;
    /** Shown while the value is none of the options. */
    placeholder?: string;
    className?: string;
    disabled?: boolean;
    searchable?: boolean;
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

    const choose = (next: string) => {
        if (value === undefined) {
            setInner(next);
        }

        onValueChange?.(next);
    };
    const isOffered = options.some((o) => String(o.value) === current);
    const field = { id, className, disabled };
    const aria = { 'aria-invalid': invalid, 'aria-describedby': describedBy };

    const list = searchable ? (
        <SearchList
            {...field}
            {...aria}
            value={current}
            options={options}
            onChange={choose}
        />
    ) : (
        <Select
            value={placeholder && !isOffered ? '' : toItem(current)}
            onValueChange={(v) => choose(fromItem(v))}
            disabled={disabled}
        >
            <SelectTrigger id={id} className={className} {...aria}>
                <SelectValue placeholder={placeholder} />
            </SelectTrigger>
            <SelectContent>
                <SelectGroup>
                    {options.map((o) => (
                        <SelectItem
                            key={String(o.value)}
                            value={toItem(String(o.value))}
                            disabled={o.disabled}
                        >
                            {o.label}
                        </SelectItem>
                    ))}
                </SelectGroup>
            </SelectContent>
        </Select>
    );

    return (
        <>
            {list}
            {name && (
                <input ref={hidden} type="hidden" name={name} value={current} />
            )}
        </>
    );
}
