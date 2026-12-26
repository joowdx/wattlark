import { useEffect, useRef } from 'react';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';

/** Finds a meter by its address when the scan did not; what was typed stays (022 AS2-11). */
export default function MeterAddress({
    ip,
    onType,
    error,
    looking,
    disabled,
    onFind,
}: {
    ip: string;
    onType: (ip: string) => void;
    error?: string;
    /** This address is being looked at. */
    looking: boolean;
    disabled: boolean;
    onFind: (ip: string) => void;
}) {
    const form = useRef<HTMLFormElement>(null);

    useEffect(() => {
        if (error) {
            form.current?.querySelector('input')?.focus();
        }
    }, [error, looking]);

    return (
        <form
            ref={form}
            noValidate
            className="flex flex-col items-start gap-3"
            onSubmit={(e) => {
                e.preventDefault();

                if (!disabled && ip.trim() !== '') {
                    onFind(ip.trim());
                }
            }}
        >
            <Field
                id="meter-address"
                label="Not in the list? Type its IP address"
                hint="Shown in the maker's app."
                inputMode="decimal"
                autoComplete="off"
                className="w-full"
                value={ip}
                onChange={(e) => onType(e.target.value)}
                error={error}
            />
            <Button
                type="submit"
                variant="outline"
                disabled={disabled || ip.trim() === ''}
                aria-busy={looking || undefined}
            >
                {looking ? 'Looking…' : 'Find'}
            </Button>
        </form>
    );
}
