import type { ComponentProps, ReactNode } from 'react';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { cn } from '@/lib/utils';

/**
 * A labelled field with its message underneath (DESIGN.md "Inputs / Fields"): the label above,
 * the error in ink below and tied to the input with `aria-describedby`, never red.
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
        <div className={cn('grid gap-1.5', className)}>
            <Label htmlFor={id}>{label}</Label>
            {children ?? (
                <Input
                    id={id}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={described || undefined}
                    {...input}
                />
            )}
            {hint && (
                <p
                    id={`${id}-hint`}
                    className="text-[13px] text-muted-foreground"
                >
                    {hint}
                </p>
            )}
            {error && (
                <p id={`${id}-error`} className="text-[13px] text-foreground">
                    {error}
                </p>
            )}
        </div>
    );
}
