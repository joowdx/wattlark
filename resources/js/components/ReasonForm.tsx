import { useId, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import { useKept } from '@/hooks/useOverlay';

const MOST = 200;

/** Asks why in an overlay, and passes on what was written. */
export default function ReasonForm({
    label = 'Why?',
    save,
    start = '',
    error,
    disabled,
    children,
    onSave,
}: {
    label?: string;
    save: string;
    /** What was written before, to add to. */
    start?: string;
    /** What the server said about the last one. */
    error?: string;
    disabled: boolean;
    /** Buttons beside the one that saves. */
    children?: ReactNode;
    onSave: (reason: string) => void;
}) {
    const id = useId();
    const form = useRef<HTMLFormElement>(null);
    const [reason, setReason] = useState(start);
    const [missing, setMissing] = useState(false);
    useKept(() => form.current!);

    return (
        <form
            ref={form}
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
                name="reason"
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
