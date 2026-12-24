import type { ComponentProps, ReactNode } from 'react';
import {
    Field as FieldRow,
    FieldDescription,
    FieldError,
    FieldLabel,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/utils';

/**
 * A labelled field with its message underneath, the label above,
 * the error below and tied to the input with `aria-describedby`.
 */
export default function Field({
    id,
    label,
    error,
    hint,
    className,
    children,
    ...input
}: ComponentProps<'input'> & {
    id: string;
    label: ReactNode;
    error?: string;
    hint?: ReactNode;
    children?: ReactNode;
}) {
    const described = [error && `${id}-error`, hint && `${id}-hint`]
        .filter(Boolean)
        .join(' ');

    return (
        <FieldRow
            data-invalid={error ? true : undefined}
            className={cn('w-auto gap-1.5', className)}
        >
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
            {children ?? (
                <Input
                    id={id}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={described || undefined}
                    {...input}
                />
            )}
            {hint && (
                <FieldDescription id={`${id}-hint`}>{hint}</FieldDescription>
            )}
            <FieldError id={`${id}-error`} className="font-semibold">
                {error}
            </FieldError>
        </FieldRow>
    );
}
