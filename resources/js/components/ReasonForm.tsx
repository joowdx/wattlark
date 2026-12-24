import { useId, useState } from 'react';
import type { ReactNode } from 'react';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';

const MOST = 200;

/** Asks why, and passes on what was written. */
export default function ReasonForm({
    label = 'Why?',
    save,
    error,
    disabled,
    children,
    onSave,
}: {
    label?: string;
    save: string;
    /** What the server said about the last one. */
    error?: string;
    disabled: boolean;
    /** Buttons beside the one that saves. */
    children?: ReactNode;
    onSave: (reason: string) => void;
}) {
    const id = useId();
    const [reason, setReason] = useState('');
    const [missing, setMissing] = useState(false);

    return (
        <form
            noValidate
            className="flex flex-col gap-4"
            onSubmit={(e) => {
                e.preventDefault();
                const written = reason.trim();
                setMissing(written === '');

                if (written === '') {
                    document.getElementById(id)?.focus();
                } else {
                    onSave(written);
                }
            }}
        >
            <Field
                id={id}
                label={label}
                value={reason}
                maxLength={MOST}
                autoComplete="off"
                error={missing ? 'A reason is needed.' : error}
                onChange={(e) => {
                    setReason(e.target.value);
                    setMissing(false);
                }}
            />
            <div className="flex flex-wrap gap-2">
                <Button type="submit" disabled={disabled}>
                    {save}
                </Button>
                {children}
            </div>
        </form>
    );
}
