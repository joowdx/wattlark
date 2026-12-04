import { cn } from '@/lib/utils';

/** Inertia's `errors` prop: field messages, plus `_code` for a 001 refusal (contracts/ui-pages.md). */
export type FormErrors = Partial<Record<string, string>> & { _code?: string };

/**
 * A refusal that is not about one field (e.g. `device_assigned_elsewhere`): shown above the form
 * as an ink sentence, never red (DESIGN.md "Inputs / Fields"). Field messages stay by their
 * fields; this shows the first message only when `_code` is set.
 */
export default function FormError({
    errors,
    className,
}: {
    errors: FormErrors;
    className?: string;
}) {
    const code = errors._code;

    if (!code) {
        return null;
    }

    const message =
        Object.entries(errors).find(([k, v]) => k !== '_code' && v)?.[1] ??
        'The server refused this change.';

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
