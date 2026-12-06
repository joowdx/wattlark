import { useState } from 'react';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import { localDateTime } from '@/lib/time';

export type WindowFields = {
    from?: string;
    to?: string;
    last?: string;
};

/**
 * The shown window as from–to fields in the shop's time. The server checks what is sent; the
 * fields re-fill whenever the shown window moves.
 */
export default function ReadingsWindowBar({
    fromMs,
    toMs,
    tz,
    fields,
    onSubmit,
}: {
    fromMs: number;
    toMs: number;
    tz: string;
    fields: WindowFields;
    onSubmit: (from: string, to: string) => void;
}) {
    const [shown, setShown] = useState({ fromMs, toMs });
    const [from, setFrom] = useState(() => localDateTime(fromMs, tz));
    const [to, setTo] = useState(() => localDateTime(toMs, tz));

    if (shown.fromMs !== fromMs || shown.toMs !== toMs) {
        setShown({ fromMs, toMs });
        setFrom(localDateTime(fromMs, tz));
        setTo(localDateTime(toMs, tz));
    }

    return (
        <form
            onSubmit={(e) => {
                e.preventDefault();
                onSubmit(from, to);
            }}
            aria-label="Window"
            noValidate
            className="flex flex-wrap items-start gap-3"
        >
            <Field
                id="window-from"
                label="From"
                type="datetime-local"
                step={1}
                value={from}
                onChange={(e) => setFrom(e.target.value)}
                error={fields.from}
                className="min-w-52 flex-1"
            />
            <Field
                id="window-to"
                label="To"
                type="datetime-local"
                step={1}
                value={to}
                onChange={(e) => setTo(e.target.value)}
                error={fields.to ?? fields.last}
                className="min-w-52 flex-1"
            />
            <Button type="submit" className="mt-[1.375rem] min-h-11">
                Show
            </Button>
        </form>
    );
}
