import { AlertCircle } from 'lucide-react';
import { Alert, AlertDescription } from '@/components/ui/alert';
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
 * A refusal that is not about one field (e.g. `device_assigned_elsewhere`): a destructive alert
 * above the form. Field messages stay by their fields; this shows `_form`, the sentence
 * src/http/web_errors.rs gives such a refusal.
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
        <Alert variant="destructive" data-code={code} className={cn(className)}>
            <AlertCircle />
            <AlertDescription>{message}</AlertDescription>
        </Alert>
    );
}
