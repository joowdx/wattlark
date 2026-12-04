import { cn } from '@/lib/utils';

/**
 * Inertia's `errors` prop: field messages, plus `_code` for a 001 refusal (contracts/ui-pages.md)
 * and `_form`, the sentence of a refusal that is not about one field.
 */
export type FormErrors = Partial<Record<string, string>> & {
    _code?: string;
    _form?: string;
};

/**
 * A refusal that is not about one field (e.g. `device_assigned_elsewhere`): shown above the form
 * as an ink sentence, never red (DESIGN.md "Inputs / Fields"). Field messages stay by their
 * fields; this shows `_form`, the sentence app/Http/WebError.php gives such a refusal.
 */
export default function FormError({
    errors,
    className,
}: {
    errors: FormErrors;
    className?: string;
}) {
    const code = errors._code;
    const message = errors._form;

    // A field refusal shows by its field only.
    if (!code || !message) {
        return null;
    }

    return (
        <p
            role="alert"
            data-code={code}
            className={cn(
                'border-l-2 border-rule py-1 pl-3 text-[15px] text-foreground',
                className,
            )}
        >
            {message}
        </p>
    );
}
