import { Link } from '@inertiajs/react';
import {
    ChevronLeftIcon,
    ChevronRightIcon,
    ChevronsLeftIcon,
    ChevronsRightIcon,
} from 'lucide-react';
import type { ReactNode } from 'react';
import { useState } from 'react';
import DateTimeField from '@/components/DateTimeField';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import {
    Tooltip,
    TooltipContent,
    TooltipTrigger,
} from '@/components/ui/tooltip';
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
 * The shown window as a from–to pair in the shop's time, and the steps through time. The server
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
        <div className="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    onSubmit(from, to);
                }}
                aria-label="Window"
                noValidate
                className="flex w-full flex-wrap items-start gap-3 sm:w-auto"
            >
                <DateTimeField
                    id="window-from"
                    label="From"
                    value={from}
                    onChange={setFrom}
                    error={fields.from}
                    className="w-full sm:w-auto"
                />
                <DateTimeField
                    id="window-to"
                    label="To"
                    value={to}
                    onChange={setTo}
                    error={fields.to ?? fields.last}
                    className="w-full sm:w-auto"
                />
                <Button
                    type="submit"
                    className="min-h-11 w-full sm:mt-[1.375rem] sm:w-auto"
                >
                    Show
                </Button>
            </form>
            <nav aria-label="Steps" className="flex gap-2">
                <ButtonGroup>
                    <Step href={links.day_back} label="A day earlier" icon>
                        <ChevronsLeftIcon />
                    </Step>
                    <Step href={links.back} label="Earlier">
                        <ChevronLeftIcon data-icon="inline-start" />
                        Earlier
                    </Step>
                    <Step href={links.forward} label="Later">
                        Later
                        <ChevronRightIcon data-icon="inline-end" />
                    </Step>
                    <Step href={links.day_forward} label="A day later" icon>
                        <ChevronsRightIcon />
                    </Step>
                </ButtonGroup>
                <Button variant="outline" className="min-h-11" asChild>
                    <Link href={links.now} preserveState preserveScroll>
                        Now
                    </Link>
                </Button>
            </nav>
        </div>
    );
}

/** A step through time; shown disabled where it would pass now. Icon-only steps carry a tooltip. */
function Step({
    href,
    label,
    icon = false,
    children,
}: {
    href: string | null;
    label: string;
    icon?: boolean;
    children: ReactNode;
}) {
    const className = icon ? 'min-h-11 min-w-11' : 'min-h-11';
    const button =
        href === null ? (
            <Button
                variant="outline"
                size={icon ? 'icon' : 'default'}
                className={className}
                aria-label={icon ? label : undefined}
                disabled
            >
                {children}
            </Button>
        ) : (
            <Button
                variant="outline"
                size={icon ? 'icon' : 'default'}
                className={className}
                asChild
            >
                <Link
                    href={href}
                    preserveState
                    preserveScroll
                    aria-label={icon ? label : undefined}
                >
                    {children}
                </Link>
            </Button>
        );

    if (!icon) {
        return button;
    }

    return (
        <Tooltip>
            <TooltipTrigger asChild>{button}</TooltipTrigger>
            <TooltipContent>{label}</TooltipContent>
        </Tooltip>
    );
}
