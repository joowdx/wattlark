import type { ComponentProps, ReactNode } from 'react';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { cn } from '@/lib/utils';

/**
 * A labelled field with its message underneath, as in the starter kit's forms: the label above,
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
                <p id={`${id}-hint`} className="text-sm text-muted-foreground">
                    {hint}
                </p>
            )}
            {error && (
                <p
                    id={`${id}-error`}
                    className="text-sm text-red-600 dark:text-red-400"
                >
                    {error}
                </p>
            )}
        </div>
    );
}
