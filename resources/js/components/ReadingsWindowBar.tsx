import { Link } from '@inertiajs/react';
import { useState } from 'react';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import { localDateTime } from '@/lib/time';

/** The step targets the server built; null where a step would pass now. */
export type WindowLinks = {
    back: string;
    forward: string | null;
    day_back: string;
    day_forward: string | null;
    now: string;
};

export type WindowFields = {
    from?: string;
    to?: string;
    last?: string;
};

/**
 * The shown window as from–to fields in the shop's time, and the steps through time. The server
 * checks what is sent; the fields re-fill whenever the shown window moves.
 */
export default function ReadingsWindowBar({
    fromMs,
    toMs,
    tz,
    fields,
    links,
    onSubmit,
}: {
    fromMs: number;
    toMs: number;
    tz: string;
    fields: WindowFields;
    links: WindowLinks;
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
        <div className="space-y-3">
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
            <nav aria-label="Steps" className="flex flex-wrap gap-2">
                <Step href={links.day_back}>A day earlier</Step>
                <Step href={links.back}>Earlier</Step>
                <Step href={links.forward}>Later</Step>
                <Step href={links.day_forward}>A day later</Step>
                <Step href={links.now}>Now</Step>
            </nav>
        </div>
    );
}

function Step({ href, children }: { href: string | null; children: string }) {
    if (href === null) {
        return null;
    }

    return (
        <Link
            href={href}
            preserveState
            preserveScroll
            className="inline-flex min-h-11 items-center rounded-md border bg-background px-3 text-sm font-medium shadow-xs hover:bg-accent hover:text-accent-foreground"
        >
            {children}
        </Link>
    );
}
